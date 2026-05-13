use serde::{Deserialize, Serialize};

use super::label::AiLabel;
use super::route::AiRoute;
use crate::provider::config::{KeySource, ProviderConfig};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AiMode {
    Label,
    Ask,
    LabelAndAsk,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiOutput {
    pub mode: AiMode,
    pub provider: String,
    pub model: String,
    pub key_source: KeySource,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    pub labels: Vec<AiLabel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route: Option<AiRoute>,
    pub warnings: Vec<String>,
}

impl AiOutput {
    pub fn label(config: &ProviderConfig, labels: Vec<AiLabel>, warnings: Vec<String>) -> Self {
        Self {
            mode: AiMode::Label,
            provider: config.provider.as_str().to_owned(),
            model: config.model.clone(),
            key_source: config.key_source,
            question: None,
            labels,
            route: None,
            warnings,
        }
    }

    pub fn ask(
        config: &ProviderConfig,
        question: String,
        route: Option<AiRoute>,
        warnings: Vec<String>,
    ) -> Self {
        Self {
            mode: AiMode::Ask,
            provider: config.provider.as_str().to_owned(),
            model: config.model.clone(),
            key_source: config.key_source,
            question: Some(question),
            labels: Vec::new(),
            route,
            warnings,
        }
    }
}
