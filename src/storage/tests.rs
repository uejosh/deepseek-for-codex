use super::*;
use tempfile::tempdir;

const FAKE: &str = "sk-test-placeholder";

#[test]
fn install_switch_restore_preserves_bytes_and_local_settings() -> Result<()> {
    let dir = tempdir()?;
    let home = dir.path().join("Codex folder – 語");
    fs::create_dir(&home)?;
    let raw = concat!(
        "\u{feff}# personal settings\r\n",
        "model_provider = 'openai'\r\nmodel = 'gpt-5'\r\nweb_search = 'disabled'\r\n",
        "[profiles.work]\r\nmodel='old'\r\n",
        "[model_providers.other]\r\nname = 'Other'\r\nwire_api = 'responses'\r\n",
        "[projects.'C:\\Code']\r\ntrust_level = 'trusted'\r\n",
        "[mcp_servers.test]\r\nargs = ['a', 'b']\r\n",
        "[desktop]\r\ntheme = 'dark'\r\n"
    );
    let path = home.join(CONFIG);
    fs::write(&path, raw)?;
    Files::load(&home)?.apply(Model::Flash, FAKE)?;
    let active = Files::load(&home)?;
    let doc = config::parse(&fs::read(&path)?)?;
    assert_eq!(doc["model"].as_str(), Some("deepseek-flash"));
    assert_eq!(doc["desktop"]["theme"].as_str(), Some("dark"));
    assert_eq!(
        doc["desktop"]["enabled-reasoning-efforts"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    assert_eq!(
        doc["projects"]["C:\\Code"]["trust_level"].as_str(),
        Some("trusted")
    );
    assert_eq!(doc["mcp_servers"]["test"]["args"][1].as_str(), Some("b"));
    assert_eq!(
        doc["model_providers"]["other"]["wire_api"].as_str(),
        Some("responses")
    );
    assert!(doc.get("profiles").is_none() && doc.get("web_search").is_none());
    assert_eq!(
        doc["model_catalog_json"].as_str(),
        Some(config::catalog_path(&home)?.as_str())
    );
    assert_eq!(
        doc["features"]["standalone_web_search"].as_bool(),
        Some(true)
    );
    assert_eq!(fs::read(home.join(MODELS))?, CATALOG);
    assert!(!active.backup.as_ref().unwrap().manifest.contains(FAKE));
    active.apply(Model::Pro, "")?;
    let switched = Files::load(&home)?;
    assert_eq!(switched.status()?.current, Some(Model::Pro));
    assert_eq!(config::parse(&fs::read(&path)?)?["model_providers"]["deepseek"]["experimental_bearer_token"].as_str(), Some(FAKE));
    assert_eq!(fs::read(home.join(BACKUP).join(CONFIG))?, raw.as_bytes());
    switched.restore()?;
    assert_eq!(fs::read(&path)?, raw.as_bytes());
    assert!(!home.join(BACKUP).exists() && !home.join(MODELS).exists());
    Ok(())
}

#[test]
fn absent_original_and_rotated_key() -> Result<()> {
    let dir = tempdir()?;
    let home = dir.path();
    Files::load(home)?.apply(Model::Pro, FAKE)?;
    Files::load(home)?.apply(Model::Pro, "sk-test-replacement")?;
    assert!(!fs::read_to_string(home.join(CONFIG))?.contains(FAKE));
    Files::load(home)?.restore()?;
    assert_eq!(fs::read_dir(home)?.count(), 1);
    assert!(Files::load(home)?.openai_selected());
    assert_eq!(
        fs::read_to_string(home.join(CONFIG))?.trim(),
        "model_provider = \"openai\""
    );
    Ok(())
}

#[test]
fn accepts_script_backups_and_old_catalog() -> Result<()> {
    let dir = tempdir()?;
    let home = dir.path();
    let backup = home.join(BACKUP);
    fs::create_dir(&backup)?;
    fs::write(
        backup.join(MANIFEST),
        "script_version=1.2.0\r\noriginal_config_existed=1\r\n",
    )?;
    fs::write(
        backup.join(CONFIG),
        "model_provider = 'openai'\nmodel = 'gpt-5'",
    )?;
    fs::write(
        home.join(MODELS),
        r#"{"models":[{"slug":"deepseek-v4-flash-vision-exp"}]}"#,
    )?;
    fs::write(
        home.join(CONFIG),
        "model_provider='deepseek'\nmodel='deepseek-v4-flash'\n[model_providers.deepseek]\nbase_url='https://api.deepseek.com/'\nexperimental_bearer_token='sk-test-placeholder'\n",
    )?;
    Files::load(home)?.apply(Model::Flash, "")?;
    assert_eq!(fs::read(home.join(MODELS))?, CATALOG);
    fs::write(home.join(CONFIG), "broken = [")?;
    Files::load(home)?.restore()?;
    assert_eq!(
        fs::read_to_string(home.join(CONFIG))?,
        "model_provider = 'openai'\nmodel = 'gpt-5'"
    );
    Ok(())
}

#[test]
fn bad_inputs_and_stale_files_never_start_installation() -> Result<()> {
    let dir = tempdir()?;
    let home = dir.path();
    let first = Files::load(home)?;
    for invalid in ["", "sk-", "secret", "sk-\"s", "sk-test\nattack"] {
        assert!(first.apply(Model::Flash, invalid).is_err());
    }
    fs::write(home.join(CONFIG), "model = 'someone-else'")?;
    assert!(first.apply(Model::Flash, FAKE).is_err());
    fs::write(home.join(CONFIG), "broken = sk-do-not-echo")?;
    let error = Files::load(home)?.apply(Model::Flash, FAKE).unwrap_err();
    assert!(!format!("{error:#}").contains("do-not-echo"));
    fs::remove_file(home.join(CONFIG))?;
    fs::write(home.join(MODELS), "custom catalog")?;
    assert!(Files::load(home)?.apply(Model::Flash, FAKE).is_err());
    assert_eq!(fs::read_to_string(home.join(MODELS))?, "custom catalog");
    assert!(!home.join(BACKUP).exists());
    Ok(())
}

#[test]
fn inline_and_dotted_settings_survive() -> Result<()> {
    for features in [
        "features = { custom = true, standalone_web_search = false }",
        "features.custom = true",
    ] {
        let dir = tempdir()?;
        let home = dir.path();
        fs::write(
            home.join(CONFIG),
            format!("{features}\ndesktop = {{ theme = 'light' }}\n"),
        )?;
        Files::load(home)?.apply(Model::Flash, FAKE)?;
        let doc = config::parse(&fs::read(home.join(CONFIG))?)?;
        assert_eq!(doc["features"]["custom"].as_bool(), Some(true));
        assert_eq!(
            doc["features"]["standalone_web_search"].as_bool(),
            Some(true)
        );
        assert_eq!(doc["desktop"]["theme"].as_str(), Some("light"));
    }
    Ok(())
}

#[test]
fn incomplete_backup_and_foreign_catalog_are_protected() -> Result<()> {
    let dir = tempdir()?;
    let home = dir.path();
    Files::load(home)?.apply(Model::Pro, FAKE)?;
    fs::write(home.join(MODELS), r#"{"models":[{"slug":"other"}]}"#)?;
    let state = Files::load(home)?;
    assert!(state.restore().is_err());
    assert!(state.apply(Model::Flash, "").is_err());
    fs::remove_file(home.join(BACKUP).join(MANIFEST))?;
    assert!(Files::load(home).is_err());
    Ok(())
}

#[test]
fn removes_stale_routes_in_the_original_backup() -> Result<()> {
    let dir = tempdir()?;
    let home = dir.path();
    let original = r#"
model_provider = 'deepseek'
model = 'deepseek-v4-pro'
model_catalog_json = 'C:\Old\models.json'
forced_login_method = 'api'
preferred_auth_method = 'apikey'
openai_base_url = 'https://api.deepseek.com/'
profile = 'work'
review_model = 'deepseek-flash'
[profiles.work]
model_provider = 'deepseek'
[model_providers.deepseek]
experimental_bearer_token = 'sk-test-placeholder'
[model_providers.other]
name = 'Other'
wire_api = 'chat'
[desktop]
theme = 'dark'
[projects.'C:\My Project']
trust_level = 'trusted'
"#;
    fs::write(home.join(CONFIG), original)?;
    Files::load(home)?.apply(Model::Flash, FAKE)?;
    Files::load(home)?.restore()?;
    let files = Files::load(home)?;
    assert!(files.openai_selected() && files.backup.is_none() && files.models.is_none());
    let doc = config::parse(files.config.as_deref().unwrap())?;
    for key in [
        "model",
        "review_model",
        "profile",
        "forced_login_method",
        "preferred_auth_method",
        "openai_base_url",
        "model_catalog_json",
    ] {
        assert!(doc.get(key).is_none(), "unexpected {key}");
    }
    assert!(config::provider(&doc).is_none());
    assert_eq!(
        doc["model_providers"]["other"]["name"].as_str(),
        Some("Other")
    );
    assert_eq!(
        doc["model_providers"]["other"]["wire_api"].as_str(),
        Some("responses")
    );
    assert_eq!(doc["desktop"]["theme"].as_str(), Some("dark"));
    assert_eq!(
        doc["projects"][r"C:\My Project"]["trust_level"].as_str(),
        Some("trusted")
    );
    let copy = fs::read_dir(home)?
        .filter_map(Result::ok)
        .find(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("before-openai-")
        })
        .unwrap();
    assert_eq!(fs::read_to_string(copy.path().join(CONFIG))?, original);
    Ok(())
}

#[test]
fn repairs_after_old_restore_consumed_backup_without_touching_account_or_chats() -> Result<()> {
    for catalog in [None, Some(CATALOG), Some(b"other catalog".as_slice())] {
        let dir = tempdir()?;
        let home = dir.path();
        let path = home.join(CONFIG);
        let doc = config::parse(b"[mcp_servers.demo]\ncommand='test'\n[desktop]\ntheme='light'\n")?;
        let raw = config::configure(doc, home, Model::Pro, true, Some(FAKE))?;
        fs::write(&path, &raw)?;
        if let Some(data) = catalog {
            fs::write(home.join(MODELS), data)?;
        }
        for name in ["auth.json", "history.jsonl", ".codex-global-state.json"] {
            fs::write(home.join(name), "unchanged")?;
        }
        let files = Files::load(home)?;
        assert!(!files.openai_selected());
        files.restore()?;
        let restored = Files::load(home)?;
        assert!(restored.openai_selected());
        assert_eq!(
            restored.models.as_deref(),
            catalog.filter(|data| *data != CATALOG)
        );
        let doc = config::parse(&fs::read(&path)?)?;
        assert!(config::provider(&doc).is_none());
        assert_eq!(doc["mcp_servers"]["demo"]["command"].as_str(), Some("test"));
        assert_eq!(doc["desktop"]["theme"].as_str(), Some("light"));
        assert!(doc["desktop"].get("enabled-reasoning-efforts").is_none());
        for name in ["auth.json", "history.jsonl", ".codex-global-state.json"] {
            assert_eq!(fs::read_to_string(home.join(name))?, "unchanged");
        }
        assert!(restored.plan_restore()?.safety_copy.is_none());
    }
    Ok(())
}

#[test]
fn stale_model_or_catalog_alone_cannot_override_openai() -> Result<()> {
    for value in [
        "model = 'deepseek-v4-pro'",
        "model_catalog_json = 'models.json'",
    ] {
        let source = format!("model_provider = 'openai'\n{value}\n");
        let raw = config::restore_openai(source.as_bytes())?;
        let doc = config::parse(&raw)?;
        assert!(config::openai_selected(&doc));
        assert!(doc.get("model").is_none() && doc.get("model_catalog_json").is_none());
    }
    Ok(())
}

#[test]
fn recovery_refuses_to_overwrite_changes_after_confirmation() -> Result<()> {
    let dir = tempdir()?;
    let home = dir.path();
    fs::write(home.join(CONFIG), "model = 'deepseek-flash'")?;
    let files = Files::load(home)?;
    fs::write(home.join(CONFIG), "# changed outside the app")?;
    assert!(files.restore().is_err());
    assert_eq!(
        fs::read_to_string(home.join(CONFIG))?,
        "# changed outside the app"
    );
    assert_eq!(fs::read_dir(home)?.count(), 1);
    Ok(())
}

// Run this separately in CI with the native Codex binary. A file-only check
// would miss a working provider with the wrong picker or new-thread default.
#[test]
#[ignore = "requires CODEX_TEST_BIN pointing to a Codex executable"]
fn codex_starts_new_gpt_threads_after_restore_and_repair() -> Result<()> {
    let dir = tempdir()?;
    let home = dir.path();
    // A previous script can leave a stale model plus a legacy custom provider.
    fs::write(
        home.join(CONFIG),
        concat!(
            "model = 'deepseek-v4-pro'\n",
            "[model_providers.other]\nname = 'Other'\n",
            "wire_api = 'chat'\nbase_url = 'https://example.invalid/'\n"
        ),
    )?;
    Files::load(home)?.apply(Model::Flash, FAKE)?;
    let active = Files::load(home)?;
    check_new_thread(home, "deepseek", "deepseek-flash")?;
    Files::load(home)?.restore()?;
    check_new_thread(home, "openai", "gpt-")?;

    // Simulate a v1.0.0 restore which has spent its backup but left DeepSeek.
    fs::write(home.join(CONFIG), active.config.unwrap())?;
    fs::write(home.join(MODELS), CATALOG)?;
    Files::load(home)?.restore()?;
    check_new_thread(home, "openai", "gpt-")
}

fn check_new_thread(home: &Path, provider: &str, prefix: &str) -> Result<()> {
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    let mut child = Command::new(env::var_os("CODEX_TEST_BIN").context("Set CODEX_TEST_BIN")?)
        .args(["app-server", "--stdio"])
        .env("CODEX_HOME", home)
        .env_remove("OPENAI_API_KEY")
        .env_remove("DEEPSEEK_API_KEY")
        .current_dir(home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let result = (|| -> Result<()> {
        let mut input = child.stdin.take().unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut request = |id: u32, method: &str, params: Value| -> Result<Value> {
            writeln!(
                input,
                "{}",
                json!({"id": id, "method": method, "params": params})
            )?;
            for line in lines.by_ref() {
                let response: Value = serde_json::from_str(&line?)?;
                if response["id"] == id {
                    ensure!(
                        response.get("error").is_none(),
                        "{method} failed: {}",
                        response["error"]
                    );
                    if method == "initialize" {
                        writeln!(input, "{}", json!({"method": "initialized", "params": {}}))?;
                    }
                    return Ok(response["result"].clone());
                }
            }
            bail!("Codex exited during {method}")
        };
        request(
            1,
            "initialize",
            json!({"clientInfo":{"name":"restore_test","title":"Restore Test","version":"1.0.1"}}),
        )?;
        let models = request(2, "model/list", json!({}))?;
        let list = models["data"].as_array().context("Missing model list")?;
        let default = list
            .iter()
            .find(|m| m["isDefault"] == true)
            .context("Missing default")?;
        ensure!(
            default["id"]
                .as_str()
                .is_some_and(|s| s.starts_with(prefix)),
            "Unexpected default {}",
            default["id"]
        );
        if provider == "openai" {
            ensure!(
                !list
                    .iter()
                    .any(|m| m["id"].as_str().is_some_and(|s| s.contains("deepseek"))),
                "DeepSeek remains in model list"
            );
        }
        let thread = request(3, "thread/start", json!({"ephemeral":true,"cwd":home}))?;
        println!(
            "Codex default {} / new thread {} {}",
            default["id"], thread["modelProvider"], thread["model"]
        );
        ensure!(thread["modelProvider"] == provider, "Unexpected provider");
        ensure!(
            thread["model"]
                .as_str()
                .is_some_and(|s| s.starts_with(prefix)),
            "Unexpected new thread model"
        );
        Ok(())
    })();
    let _ = child.kill();
    child.wait()?;
    result
}
