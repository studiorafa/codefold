use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::config::settings::AiSettings;
use crate::error::AiError;
use crate::provider::config::AiProvider;

pub const CODEFOLD_CONFIG_ENV: &str = "CODEFOLD_CONFIG";

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PartialConfig {
    pub ai: Option<PartialAiSettings>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PartialAiSettings {
    pub provider: Option<String>,
    pub model: Option<String>,
    pub pack: Option<PartialPackSettings>,
    pub output: Option<PartialOutputSettings>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PartialPackSettings {
    pub budget: Option<PartialBudgetSettings>,
    pub alias: Option<PartialAliasSettings>,
    pub candidates: Option<PartialCandidateSettings>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PartialBudgetSettings {
    pub max_chars_per_pocket: Option<usize>,
    pub max_total_chars: Option<usize>,
    pub max_pockets: Option<usize>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PartialAliasSettings {
    pub identifier_min_occurrences: Option<usize>,
    pub string_min_occurrences: Option<usize>,
    pub path_min_occurrences: Option<usize>,
    pub line_min_occurrences: Option<usize>,
    pub min_estimated_saving_chars: Option<usize>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PartialCandidateSettings {
    pub max_candidates: Option<usize>,
    pub alias_length_estimate: Option<usize>,
    pub long_identifier_min_chars: Option<usize>,
    pub string_literal_min_chars: Option<usize>,
    pub path_min_segments: Option<usize>,
    pub repeated_line_min_chars: Option<usize>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PartialOutputSettings {
    pub max_summary_chars: Option<usize>,
    pub max_reason_chars: Option<usize>,
}

impl PartialConfig {
    pub fn apply_to(self, settings: &mut AiSettings) -> Result<(), AiError> {
        let Some(ai) = self.ai else {
            return Ok(());
        };

        if let Some(provider) = ai.provider {
            settings.provider = AiProvider::parse(&provider)?;
        }
        if let Some(model) = ai.model {
            settings.model = model;
        }
        if let Some(pack) = ai.pack {
            pack.apply_to(settings);
        }
        if let Some(output) = ai.output {
            if let Some(value) = output.max_summary_chars {
                settings.output.max_summary_chars = value;
            }
            if let Some(value) = output.max_reason_chars {
                settings.output.max_reason_chars = value;
            }
        }

        Ok(())
    }
}

impl PartialPackSettings {
    fn apply_to(self, settings: &mut AiSettings) {
        if let Some(budget) = self.budget {
            if let Some(value) = budget.max_chars_per_pocket {
                settings.pack.budget.max_chars_per_pocket = value;
            }
            if let Some(value) = budget.max_total_chars {
                settings.pack.budget.max_total_chars = value;
            }
            if let Some(value) = budget.max_pockets {
                settings.pack.budget.max_pockets = value;
            }
        }
        if let Some(alias) = self.alias {
            if let Some(value) = alias.identifier_min_occurrences {
                settings.pack.alias.identifier_min_occurrences = value;
            }
            if let Some(value) = alias.string_min_occurrences {
                settings.pack.alias.string_min_occurrences = value;
            }
            if let Some(value) = alias.path_min_occurrences {
                settings.pack.alias.path_min_occurrences = value;
            }
            if let Some(value) = alias.line_min_occurrences {
                settings.pack.alias.line_min_occurrences = value;
            }
            if let Some(value) = alias.min_estimated_saving_chars {
                settings.pack.alias.min_estimated_saving_chars = value;
            }
        }
        if let Some(candidates) = self.candidates {
            if let Some(value) = candidates.max_candidates {
                settings.pack.candidates.max_candidates = value;
            }
            if let Some(value) = candidates.alias_length_estimate {
                settings.pack.candidates.alias_length_estimate = value;
            }
            if let Some(value) = candidates.long_identifier_min_chars {
                settings.pack.candidates.long_identifier_min_chars = value;
            }
            if let Some(value) = candidates.string_literal_min_chars {
                settings.pack.candidates.string_literal_min_chars = value;
            }
            if let Some(value) = candidates.path_min_segments {
                settings.pack.candidates.path_min_segments = value;
            }
            if let Some(value) = candidates.repeated_line_min_chars {
                settings.pack.candidates.repeated_line_min_chars = value;
            }
        }
    }
}

pub fn load_config_file(path: &Path) -> Result<PartialConfig, AiError> {
    let text = fs::read_to_string(path).map_err(|error| AiError::ConfigFile {
        path: path.display().to_string(),
        message: error.to_string(),
    })?;
    toml::from_str(&text).map_err(|error| AiError::ConfigFile {
        path: path.display().to_string(),
        message: error.to_string(),
    })
}

pub fn default_config_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|path| path.join("codefold").join("config.toml"))
    }
    #[cfg(target_os = "macos")]
    {
        env::var_os("HOME").map(PathBuf::from).map(|path| {
            path.join("Library")
                .join("Application Support")
                .join("codefold")
                .join("config.toml")
        })
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .map(|path| path.join("codefold").join("config.toml"))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
    {
        None
    }
}
