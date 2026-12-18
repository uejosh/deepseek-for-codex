//! The managed settings follow DeepSeek's Windows setup script v1.7.0.
use anyhow::{Context, Result, ensure};
use std::path::Path;
use toml_edit::{Array, DocumentMut, Item, Table, TableLike, value};

pub const CATALOG: &[u8] = include_bytes!("../assets/models.json");
pub const BASE_URL: &str = "https://api.deepseek.com/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Flash,
    Pro,
}

impl Model {
    pub const ALL: [Self; 2] = [Self::Flash, Self::Pro];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Flash => "deepseek-flash",
            Self::Pro => "deepseek-v4-pro",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Flash => "DeepSeek Flash",
            Self::Pro => "DeepSeek V4 Pro",
        }
    }
}

pub fn parse(raw: &[u8]) -> Result<DocumentMut> {
    let text = std::str::from_utf8(raw).context("Save config.toml as UTF-8, then refresh.")?;
    // Never pass a TOML diagnostic through to the UI. It can quote a secret.
    text.trim_start_matches('\u{feff}')
        .parse::<DocumentMut>()
        .map_err(|e| {
            let line = e.span().map_or(1, |span| {
                text.as_bytes()[..span.start]
                    .iter()
                    .filter(|&&c| c == b'\n')
                    .count()
                    + 1
            });
            anyhow::anyhow!("Invalid config.toml near line {line}. Fix the file and refresh.")
        })
}

pub fn validate_key(key: &str) -> Result<()> {
    ensure!(
        key.starts_with("sk-") && key.len() > 3,
        "Enter a DeepSeek API key starting with sk-."
    );
    ensure!(
        key.bytes().all(|b| b.is_ascii_graphic() && b != b'"'),
        "Remove spaces, quotes and line breaks from the key."
    );
    Ok(())
}

pub fn catalog_models(raw: &[u8]) -> Result<Vec<String>> {
    let json: serde_json::Value =
        serde_json::from_slice(raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(raw))
            .context("Invalid models.json")?;
    json["models"]
        .as_array()
        .context("No model list in models.json")?
        .iter()
        .map(|m| {
            m["slug"]
                .as_str()
                .map(String::from)
                .context("Missing model slug")
        })
        .collect()
}

pub fn provider(doc: &DocumentMut) -> Option<&dyn TableLike> {
    doc.get("model_providers")?.get("deepseek")?.as_table_like()
}

fn table<'a>(root: &'a mut dyn TableLike, name: &str) -> Result<&'a mut dyn TableLike> {
    root.entry(name)
        .or_insert_with(|| {
            let mut section = Table::new();
            section.set_implicit(true);
            Item::Table(section)
        })
        .as_table_like_mut()
        .with_context(|| format!("Expected a table for {name} in config.toml."))
}

pub const CONFLICTS: &[&str] = &[
    "profile",
    "profiles",
    "oss_provider",
    "openai_base_url",
    "model_context_window",
    "model_auto_compact_token_limit",
    "model_auto_compact_token_limit_scope",
    "base_instructions",
    "model_instructions_file",
    "compact_prompt",
    "experimental_compact_prompt_file",
    "service_tier",
    "model_verbosity",
    "model_reasoning_summary",
    "plan_mode_reasoning_effort",
    "experimental_use_unified_exec_tool",
];

pub fn catalog_path(home: &Path) -> Result<String> {
    Ok(home
        .join("models.json")
        .to_str()
        .context("The Codex folder path must be valid Unicode.")?
        .replace('\\', "/"))
}

/// With a previous install, keep the user's provider, token and reasoning preferences.
pub fn configure(
    mut doc: DocumentMut,
    home: &Path,
    model: Model,
    installing: bool,
    key: Option<&str>,
) -> Result<Vec<u8>> {
    if let Some(key) = key {
        validate_key(key)?;
    }
    if installing {
        ensure!(key.is_some(), "Enter a DeepSeek API key.");
        for &name in CONFLICTS {
            doc.remove(name);
        }
        doc["model_provider"] = value("deepseek");
        doc["preferred_auth_method"] = value("apikey");
        doc["forced_login_method"] = value("api");
        doc["model_reasoning_effort"] = value("high");
        let providers = table(doc.as_table_mut(), "model_providers")?;
        providers.remove("deepseek");
        for (_, item) in providers.iter_mut() {
            if let Some(other) = item.as_table_like_mut()
                && other.get("wire_api").and_then(Item::as_str) == Some("chat")
            {
                other.insert("wire_api", value("responses"));
            }
        }
    }
    doc["model"] = value(model.slug());
    doc["model_catalog_json"] = value(catalog_path(home)?);
    doc["show_raw_agent_reasoning"] = value(true);
    doc["suppress_unstable_features_warning"] = value(true);
    doc.remove("web_search");
    table(doc.as_table_mut(), "features")?.insert("standalone_web_search", value(true));
    let efforts: Array = ["low", "medium", "high", "xhigh", "ultra", "max"]
        .into_iter()
        .collect();
    table(doc.as_table_mut(), "desktop")?.insert("enabled-reasoning-efforts", value(efforts));

    let providers = table(doc.as_table_mut(), "model_providers")?;
    let deepseek = table(providers, "deepseek")?;
    deepseek.insert("name", value("deepseek"));
    deepseek.insert("base_url", value(BASE_URL));
    deepseek.insert("wire_api", value("responses"));
    deepseek.insert("supports_standalone_web_search", value(true));
    if let Some(key) = key {
        deepseek.insert("experimental_bearer_token", value(key));
    }
    let bytes = doc.to_string().into_bytes();
    let checked = parse(&bytes)?;
    ensure!(
        checked.get("model").and_then(Item::as_str) == Some(model.slug())
            && provider(&checked)
                .and_then(|p| p.get("experimental_bearer_token"))
                .and_then(Item::as_str)
                .is_some_and(|s| !s.is_empty()),
        "Could not verify the new provider settings."
    );
    ensure!(
        catalog_models(CATALOG)? == Model::ALL.map(Model::slug),
        "The bundled model catalog is invalid."
    );
    Ok(bytes)
}
