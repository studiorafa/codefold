use std::env;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::config::env::apply_env;
use crate::config::file::{default_config_path, load_config_file, CODEFOLD_CONFIG_ENV};
use crate::config::settings::AiSettings;
use crate::config::validate::validate_settings;
use crate::error::AiError;

pub fn load_ai_settings(explicit_config: Option<&Path>) -> Result<AiSettings, AiError> {
    let mut settings = AiSettings::default();
    if let Some(path) = resolve_config_path(explicit_config)? {
        if path.exists() {
            load_config_file(&path)?.apply_to(&mut settings)?;
        } else if explicit_config.is_some() || env::var_os(CODEFOLD_CONFIG_ENV).is_some() {
            return Err(AiError::ConfigFile {
                path: path.display().to_string(),
                message: "config file does not exist".to_owned(),
            });
        }
    }
    apply_env(&mut settings)?;
    validate_settings(&settings)?;
    Ok(settings)
}

pub fn resolve_config_path(explicit_config: Option<&Path>) -> Result<Option<PathBuf>, AiError> {
    if let Some(path) = explicit_config {
        return Ok(Some(path.to_path_buf()));
    }
    if let Some(path) = env::var_os(CODEFOLD_CONFIG_ENV) {
        return Ok(Some(PathBuf::from(path)));
    }
    Ok(default_config_path())
}

pub fn render_default_settings() -> Result<String, AiError> {
    render_config_file(&AiSettings::default(), "<defaults>")
}

pub fn render_settings(settings: &AiSettings) -> Result<String, AiError> {
    render_config_file(settings, "<settings>")
}

fn render_config_file(settings: &AiSettings, path: &str) -> Result<String, AiError> {
    toml::to_string_pretty(&SerializableConfig { ai: settings }).map_err(|error| {
        AiError::ConfigFile {
            path: path.to_owned(),
            message: error.to_string(),
        }
    })
}

#[derive(Serialize)]
struct SerializableConfig<'a> {
    ai: &'a AiSettings,
}
