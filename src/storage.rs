//! Capture the exact state the user reviews, then check it again before committing.
use crate::config::{self, BASE_URL, CATALOG, Model};
use anyhow::{Context, Result, bail, ensure};
use std::{
    env, fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use toml_edit::Item;

const BACKUP: &str = "backup-deepseek";
const CONFIG: &str = "config.toml";
const MODELS: &str = "models.json";
const MANIFEST: &str = "manifest.txt";

pub fn codex_home() -> Result<PathBuf> {
    let dir = env::var_os("CODEX_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|p| p.join(".codex")))
        .context("Set CODEX_HOME to your Codex folder and restart this app.")?;
    Ok(std::path::absolute(dir)?)
}

#[derive(PartialEq)]
pub struct Backup {
    pub original: Option<Vec<u8>>,
    manifest: String,
}

impl Backup {
    pub fn date(&self) -> &str {
        self.manifest
            .lines()
            .find_map(|s| s.strip_prefix("installed_at="))
            .unwrap_or("Unknown")
    }

    fn read(path: &Path) -> Result<Option<Self>> {
        if !path.try_exists()? {
            return Ok(None);
        }
        let kind = path.symlink_metadata()?.file_type();
        ensure!(
            kind.is_dir(),
            "Check backup-deepseek. It must be a regular directory."
        );
        let manifest = read_file(&path.join(MANIFEST))?
            .map(String::from_utf8)
            .transpose()?
            .unwrap_or_default();
        let original = read_file(&path.join(CONFIG))?;
        // Early versions of the script saved only config.toml.
        let existed = manifest
            .lines()
            .find_map(|s| s.strip_prefix("original_config_existed="));
        match (existed, &original) {
            (Some("0"), None) | (Some("1") | None, Some(_)) => (),
            _ => bail!(
                "The backup is incomplete. Check config.toml and manifest.txt in backup-deepseek."
            ),
        }
        if let Some(bytes) = &original {
            config::parse(bytes).context("The backed-up configuration is invalid.")?;
        }
        Ok(Some(Self { original, manifest }))
    }
}

#[derive(PartialEq)]
pub struct Files {
    home: PathBuf,
    config: Option<Vec<u8>>,
    models: Option<Vec<u8>>,
    pub backup: Option<Backup>,
}

pub struct Restore<'a> {
    config: Vec<u8>,
    pub safety_copy: Option<&'a [u8]>,
}

#[derive(Default)]
pub struct Status {
    pub current: Option<Model>,
    pub has_key: bool,
    pub conflicts: Vec<&'static str>,
}

impl Files {
    pub fn load(home: &Path) -> Result<Self> {
        ensure!(
            home.is_dir(),
            "Codex folder not found. Launch Codex once, then refresh."
        );
        Ok(Self {
            home: home.to_owned(),
            config: read_file(&home.join(CONFIG))?,
            models: read_file(&home.join(MODELS))?,
            backup: Backup::read(&home.join(BACKUP))?,
        })
    }

    pub fn status(&self) -> Result<Status> {
        let doc = config::parse(self.config.as_deref().unwrap_or_default())?;
        if self.backup.is_none() {
            ensure!(
                self.models.is_none(),
                "A models.json file exists without a backup. To return to GPT models, choose Backup & restore. To set up DeepSeek, move the file somewhere safe first."
            );
            let conflicts = config::CONFLICTS
                .iter()
                .copied()
                .filter(|name| doc.contains_key(name))
                .collect();
            return Ok(Status {
                conflicts,
                ..Default::default()
            });
        }
        ensure!(
            self.models.is_some() && self.owns_catalog(),
            "The model catalog is missing or unrecognized. Check Backup & restore."
        );
        let provider = config::provider(&doc)
            .context("DeepSeek settings are missing. Check Backup & restore.")?;
        ensure!(
            doc.get("model_provider").and_then(Item::as_str) == Some("deepseek")
                && provider
                    .get("base_url")
                    .and_then(Item::as_str)
                    .is_some_and(|url| url.trim_end_matches('/') == BASE_URL.trim_end_matches('/')),
            "The active provider or endpoint has changed. Check Backup & restore."
        );
        let current = Model::ALL
            .into_iter()
            .find(|m| doc.get("model").and_then(Item::as_str) == Some(m.slug()));
        let has_key = provider
            .get("experimental_bearer_token")
            .and_then(Item::as_str)
            .is_some_and(|s| !s.is_empty());
        Ok(Status {
            current,
            has_key,
            conflicts: vec![],
        })
    }

    fn owns_catalog(&self) -> bool {
        self.models.as_ref().is_none_or(|raw| {
            config::catalog_models(raw).is_ok_and(|slugs| {
                !slugs.is_empty()
                    && slugs.iter().all(|s| {
                        s == "deepseek-flash"
                            || s == "deepseek-v4-pro"
                            || s.starts_with("deepseek-v4-flash")
                    })
            })
        })
    }

    pub fn openai_selected(&self) -> bool {
        self.config
            .as_deref()
            .is_some_and(|raw| config::parse(raw).is_ok_and(|doc| config::openai_selected(&doc)))
    }

    pub fn plan_restore(&self) -> Result<Restore<'_>> {
        ensure!(
            self.backup.is_none() || self.owns_catalog(),
            "Move the unrecognized models.json to a safe location before restoring, then refresh."
        );
        // A previous restore may already have consumed the only backup.
        let source = match &self.backup {
            Some(saved) => saved.original.as_deref(),
            None => self.config.as_deref(),
        };
        let config = config::restore_openai(source.unwrap_or_default())?;
        let safety_copy = source.filter(|raw| *raw != config.as_slice());
        Ok(Restore {
            config,
            safety_copy,
        })
    }

    pub fn apply(&self, model: Model, key: &str) -> Result<()> {
        let status = self.status()?;
        let key = key.trim();
        if !status.has_key || !key.is_empty() {
            config::validate_key(key)?;
        }
        let install = self.backup.is_none();
        let doc = config::parse(self.config.as_deref().unwrap_or_default())?;
        let bytes = config::configure(
            doc,
            &self.home,
            model,
            install,
            (!key.is_empty()).then_some(key),
        )?;
        self.commit(Some(&bytes), Some(CATALOG), install.then_some(model))
    }

    pub fn restore(&self) -> Result<()> {
        let plan = self.plan_restore()?;
        let copy = if let Some(bytes) = plan.safety_copy {
            let dir = tempfile::Builder::new()
                .prefix("before-openai-")
                .tempdir_in(&self.home)?;
            stage(dir.path(), bytes)?.persist(dir.path().join(CONFIG))?;
            if self.owns_catalog()
                && let Some(models) = &self.models
            {
                stage(dir.path(), models)?.persist(dir.path().join(MODELS))?;
            }
            Some(dir)
        } else {
            None
        };
        // A foreign catalog without a backup is unrelated. Disconnect it
        // through config.toml and leave the file itself untouched.
        let models = if self.owns_catalog() {
            None
        } else {
            self.models.as_deref()
        };
        self.commit(Some(&plan.config), models, None)?;
        if let Some(dir) = copy {
            dir.keep();
        }
        let written = Self::load(&self.home)?;
        ensure!(
            written.config.as_ref() == Some(&plan.config)
                && written.openai_selected()
                && written.models.as_deref() == models
                && written.backup == self.backup,
            "The Codex files changed during restore. Quit Codex, refresh and try again."
        );
        if self.backup.is_none() {
            return Ok(());
        }
        let dir = self.home.join(BACKUP);
        // Never recursively remove a directory that may contain the user's files.
        for name in [CONFIG, MANIFEST] {
            remove(&dir.join(name))
                .context("Restored settings, but the backup folder needs manual cleanup.")?;
        }
        if let Err(e) = fs::remove_dir(&dir)
            && e.kind() != ErrorKind::DirectoryNotEmpty
        {
            return Err(e)
                .context("Restored settings, but could not remove the empty backup folder.");
        }
        Ok(())
    }

    fn create_backup(&self, model: Model) -> Result<()> {
        let staging = tempfile::Builder::new()
            .prefix(".backup-")
            .tempdir_in(&self.home)?;
        if let Some(bytes) = &self.config {
            stage(staging.path(), bytes)?.persist(staging.path().join(CONFIG))?;
        }
        let manifest = format!(
            "script_version=1.7.0\ninstalled_at={}\noriginal_config_existed={}\nmodel_slug={}\nbase_url={BASE_URL}\ncatalog_value={}\ncodex_home={}\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            u8::from(self.config.is_some()),
            model.slug(),
            config::catalog_path(&self.home)?,
            self.home.display()
        );
        fs::write(staging.path().join(MANIFEST), manifest)?;
        fs::rename(staging.path(), self.home.join(BACKUP))
            .context("Could not create backup-deepseek.")?;
        Ok(())
    }

    fn commit(
        &self,
        config: Option<&[u8]>,
        models: Option<&[u8]>,
        initial: Option<Model>,
    ) -> Result<()> {
        let staged_config = config.map(|data| stage(&self.home, data)).transpose()?;
        let update_models = models != self.models.as_deref();
        let staged_models = models
            .filter(|_| update_models)
            .map(|data| stage(&self.home, data))
            .transpose()?;
        let previous_models = self
            .models
            .as_deref()
            .filter(|_| update_models)
            .map(|data| stage(&self.home, data))
            .transpose()?;
        ensure!(
            Self::load(&self.home)? == *self,
            "Codex files changed since the last refresh. Refresh and review the new settings."
        );
        if let Some(model) = initial {
            self.create_backup(model)?;
        }
        let path = self.home.join(MODELS);
        if update_models {
            replace(&path, staged_models)
                .context("Could not update models.json. Close Codex and refresh.")?;
        }
        if let Err(err) = replace(&self.home.join(CONFIG), staged_config) {
            if update_models {
                replace(&path, previous_models).context(
                    "Could not roll back models.json. Check the Codex folder before continuing.",
                )?;
            }
            return Err(err).context("Could not update config.toml. Close Codex and refresh.");
        }
        Ok(())
    }
}

fn read_file(path: &Path) -> Result<Option<Vec<u8>>> {
    match path.symlink_metadata() {
        Ok(meta) => ensure!(
            meta.is_file(),
            "Expected a regular file at {}.",
            path.display()
        ),
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    }
    fs::read(path)
        .map(Some)
        .with_context(|| format!("Could not read {}.", path.display()))
}

fn stage(home: &Path, bytes: &[u8]) -> Result<NamedTempFile> {
    let mut file =
        NamedTempFile::new_in(home).context("Check write access to the Codex folder.")?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    ensure!(
        fs::read(file.path())? == bytes,
        "Could not verify the staged file."
    );
    Ok(file)
}

fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        result => Ok(result?),
    }
}

fn replace(path: &Path, staged: Option<NamedTempFile>) -> Result<()> {
    if let Some(file) = staged {
        file.persist(path)?;
        Ok(())
    } else {
        remove(path)
    }
}

#[cfg(test)]
mod tests;
