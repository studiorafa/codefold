use std::env;

use serde::{Deserialize, Serialize};

use crate::config::defaults::DEFAULT_MODEL;
use crate::error::AiError;

pub const DEFAULT_PROVIDER: AiProvider = AiProvider::Gemini;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AiProvider {
    Gemini,
    Mock,
}

impl AiProvider {
    pub fn parse(value: &str) -> Result<Self, AiError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "gemini" => Ok(Self::Gemini),
            "mock" => Ok(Self::Mock),
            other => Err(AiError::UnsupportedProvider {
                provider: other.to_owned(),
            }),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gemini => "gemini",
            Self::Mock => "mock",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Gemini => "Gemini",
            Self::Mock => "Mock",
        }
    }

    pub fn env_key(self) -> &'static str {
        match self {
            Self::Gemini => "GEMINI_API_KEY",
            Self::Mock => "CODEFOLD_AI_MOCK_KEY",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeySource {
    Environment,
    Keychain,
    None,
    Mock,
}

impl KeySource {
    pub fn status_line(self) -> &'static str {
        match self {
            Self::Environment => "available from environment",
            Self::Keychain => "stored in OS credential store",
            Self::None => "not configured",
            Self::Mock => "mock provider",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderConfig {
    pub provider: AiProvider,
    pub model: String,
    pub key_source: KeySource,
}

impl ProviderConfig {
    pub fn from_settings(settings: &crate::config::settings::AiSettings) -> Self {
        Self {
            provider: settings.provider,
            model: settings.model.clone(),
            key_source: KeySource::None,
        }
    }

    pub fn from_env(provider: Option<&str>) -> Result<Self, AiError> {
        let provider_value = provider
            .map(str::to_owned)
            .or_else(|| env::var("CODEFOLD_AI_PROVIDER").ok())
            .unwrap_or_else(|| DEFAULT_PROVIDER.as_str().to_owned());
        let provider = AiProvider::parse(&provider_value)?;
        let model = env::var("CODEFOLD_AI_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_owned());

        Ok(Self {
            provider,
            model,
            key_source: KeySource::None,
        })
    }

    pub fn with_key_source(mut self, key_source: KeySource) -> Self {
        self.key_source = key_source;
        self
    }
}
