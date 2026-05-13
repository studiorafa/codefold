pub mod config;
pub mod error;
pub mod model;
pub mod pack;
pub mod prompt;
pub mod provider;
pub mod validate;

use codefold_core::FoldResponse;

use crate::config::settings::AiSettings;
use crate::error::AiError;
use crate::model::label::{AiLabel, AiLabelReport};
use crate::model::request::{AskAiRequest, LabelAiRequest};
use crate::model::response::{AiMode, AiOutput};
use crate::model::route::AiRoute;
use crate::pack::compressor::pack_response_with_settings;
use crate::prompt::ask::build_ask_prompt;
use crate::prompt::label::build_label_prompt;
use crate::provider::client::AiClient;
use crate::provider::config::ProviderConfig;
use crate::validate::model_json::{
    validate_label_response_with_settings, validate_route_response_with_settings,
};

pub fn label_pockets(
    client: &dyn AiClient,
    config: &ProviderConfig,
    settings: &AiSettings,
    response: &FoldResponse,
) -> AiOutput {
    let pack = pack_response_with_settings(response, &settings.pack);
    let mut warnings = pack.warnings.clone();

    if pack.pockets.is_empty() {
        warnings.push("AI labels were skipped because there are no visible pockets.".to_owned());
        return AiOutput::label(config, Vec::new(), warnings);
    }

    let prompt = build_label_prompt(&LabelAiRequest { pack });
    match client.complete_json(prompt) {
        Ok(raw) => {
            match validate_label_response_with_settings(&raw, &response.pockets, &settings.output) {
                Ok(report) => {
                    warnings.extend(report.warnings);
                    AiOutput::label(config, report.labels, warnings)
                }
                Err(error) => {
                    warnings.push(error.to_string());
                    AiOutput::label(config, Vec::new(), warnings)
                }
            }
        }
        Err(error) => {
            warnings.push(format!("AI labeling failed: {error}."));
            AiOutput::label(config, Vec::new(), warnings)
        }
    }
}

pub fn route_question(
    client: &dyn AiClient,
    config: &ProviderConfig,
    settings: &AiSettings,
    response: &FoldResponse,
    question: String,
    labels: &[AiLabel],
) -> AiOutput {
    let prompt = build_ask_prompt(&AskAiRequest {
        file: response.file.clone(),
        folded_text: response.text.clone(),
        pockets: response.pockets.clone(),
        question: question.clone(),
        labels: labels.to_vec(),
    });

    match client.complete_json(prompt) {
        Ok(raw) => match validate_route_response_with_settings(
            &raw,
            &response.pockets,
            &response.file,
            &settings.output,
        ) {
            Ok(report) => AiOutput::ask(config, question, Some(report.route), report.warnings),
            Err(error) => AiOutput::ask(config, question, None, vec![error.to_string()]),
        },
        Err(error) => AiOutput::ask(
            config,
            question,
            None,
            vec![format!("AI routing failed: {error}.")],
        ),
    }
}

pub fn merge_ai_outputs(
    config: &ProviderConfig,
    label: Option<AiOutput>,
    ask: Option<AiOutput>,
) -> AiOutput {
    match (label, ask) {
        (Some(mut label), Some(ask)) => {
            label.mode = AiMode::LabelAndAsk;
            label.question = ask.question;
            label.route = ask.route;
            label.warnings.extend(ask.warnings);
            label
        }
        (Some(label), None) => label,
        (None, Some(ask)) => ask,
        (None, None) => AiOutput::label(config, Vec::new(), Vec::new()),
    }
}

pub fn label_report(labels: Vec<AiLabel>, warnings: Vec<String>) -> AiLabelReport {
    AiLabelReport { labels, warnings }
}

pub fn route_report(route: AiRoute, warnings: Vec<String>) -> Result<AiRoute, AiError> {
    if warnings.is_empty() {
        Ok(route)
    } else {
        Err(AiError::Validation {
            message: warnings.join(" "),
        })
    }
}
