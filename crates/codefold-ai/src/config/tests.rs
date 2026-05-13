use std::fs;
use std::sync::Mutex;

use tempfile::tempdir;

use crate::config::env::apply_env;
use crate::config::file::load_config_file;
use crate::config::merge::{render_default_settings, render_settings};
use crate::config::settings::AiSettings;
use crate::config::validate::validate_settings;

static ENV_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn renders_defaults_as_ai_config_file() {
    let rendered = render_default_settings().unwrap();

    assert!(rendered.contains("[ai]"));
    assert!(rendered.contains("model = \"gemini-2.5-flash-lite\""));
    assert!(rendered.contains("[ai.pack.budget]"));
}

#[test]
fn config_file_overrides_nested_budget_and_output() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(
        &path,
        r#"
[ai]
provider = "mock"
model = "cheap-test"

[ai.pack.budget]
max_chars_per_pocket = 100
max_total_chars = 200
max_pockets = 3

[ai.output]
max_summary_chars = 80
max_reason_chars = 120
"#,
    )
    .unwrap();
    let mut settings = AiSettings::default();

    load_config_file(&path)
        .unwrap()
        .apply_to(&mut settings)
        .unwrap();

    assert_eq!(settings.provider.as_str(), "mock");
    assert_eq!(settings.model, "cheap-test");
    assert_eq!(settings.pack.budget.max_chars_per_pocket, 100);
    assert_eq!(settings.pack.budget.max_total_chars, 200);
    assert_eq!(settings.pack.budget.max_pockets, 3);
    assert_eq!(settings.output.max_summary_chars, 80);
    assert_eq!(settings.output.max_reason_chars, 120);
}

#[test]
fn invalid_budget_relationship_errors() {
    let mut settings = AiSettings::default();
    settings.pack.budget.max_chars_per_pocket = 200;
    settings.pack.budget.max_total_chars = 100;

    let error = validate_settings(&settings).unwrap_err();

    assert!(error
        .to_string()
        .contains("ai.pack.budget.max_chars_per_pocket"));
}

#[test]
fn env_overrides_configurable_values() {
    let _guard = ENV_LOCK.lock().unwrap();
    std::env::set_var("CODEFOLD_AI_PROVIDER", "mock");
    std::env::set_var("CODEFOLD_AI_MODEL", "env-model");
    std::env::set_var("CODEFOLD_AI_PACK_MAX_POCKETS", "7");
    std::env::set_var("CODEFOLD_AI_MAX_SUMMARY_CHARS", "90");
    let mut settings = AiSettings::default();

    apply_env(&mut settings).unwrap();

    std::env::remove_var("CODEFOLD_AI_PROVIDER");
    std::env::remove_var("CODEFOLD_AI_MODEL");
    std::env::remove_var("CODEFOLD_AI_PACK_MAX_POCKETS");
    std::env::remove_var("CODEFOLD_AI_MAX_SUMMARY_CHARS");

    assert_eq!(settings.provider.as_str(), "mock");
    assert_eq!(settings.model, "env-model");
    assert_eq!(settings.pack.budget.max_pockets, 7);
    assert_eq!(settings.output.max_summary_chars, 90);
}

#[test]
fn rendered_settings_round_trip_as_config_file() {
    let settings = AiSettings::default();
    let rendered = render_settings(&settings).unwrap();
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, rendered).unwrap();
    let mut loaded = AiSettings::default();

    load_config_file(&path)
        .unwrap()
        .apply_to(&mut loaded)
        .unwrap();

    assert_eq!(loaded, settings);
}
