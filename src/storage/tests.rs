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
        "model = 'old'\r\nweb_search = 'disabled'\r\n",
        "profile = 'work'\r\n[profiles.work]\r\nmodel='old'\r\n",
        "[model_providers.other]\r\nwire_api = 'chat'\r\n",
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
    assert_eq!(fs::read_dir(home)?.count(), 0);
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
    fs::write(backup.join(CONFIG), "model = 'original'")?;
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
    assert_eq!(fs::read_to_string(home.join(CONFIG))?, "model = 'original'");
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
