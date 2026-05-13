#[cfg(feature = "ai")]
use codefold_ai::model::label::AiLabel;
#[cfg(feature = "ai")]
use codefold_ai::model::response::AiOutput;
#[cfg(feature = "ai")]
use codefold_ai::model::route::AiRoute;
use codefold_core::{CodefoldError, FoldResponse};
#[cfg(feature = "ai")]
use serde_json::Value;

use crate::cli::OutputFormat;
use crate::command::CommandResult;

pub fn render(result: &CommandResult, format: OutputFormat) -> Result<String, CodefoldError> {
    match result {
        #[cfg(feature = "ai")]
        CommandResult::Message(message) => Ok(message.clone()),
        #[cfg(feature = "ai")]
        CommandResult::Fold { response, ai } => render_fold(response, ai.as_deref(), format),
        #[cfg(not(feature = "ai"))]
        CommandResult::Fold { response } => render_fold(response, format),
    }
}

#[cfg(feature = "ai")]
fn render_fold(
    response: &FoldResponse,
    ai: Option<&AiOutput>,
    format: OutputFormat,
) -> Result<String, CodefoldError> {
    match format {
        OutputFormat::Text => Ok(render_text(response, ai)),
        OutputFormat::Json => render_json_with_ai(response, ai),
    }
}

#[cfg(not(feature = "ai"))]
fn render_fold(response: &FoldResponse, format: OutputFormat) -> Result<String, CodefoldError> {
    match format {
        OutputFormat::Text => Ok(response.text.clone()),
        OutputFormat::Json => {
            serde_json::to_string_pretty(response).map_err(|error| CodefoldError::Render {
                message: error.to_string(),
            })
        }
    }
}

#[cfg(feature = "ai")]
fn render_text(response: &FoldResponse, ai: Option<&AiOutput>) -> String {
    let Some(ai) = ai else {
        return response.text.clone();
    };

    let folded = render_labels(&response.text, &ai.labels);
    let mut sections = Vec::new();
    if let Some(route) = &ai.route {
        sections.push(render_route(route));
    }
    for warning in &ai.warnings {
        sections.push(format!("warning: {}", warning));
    }
    sections.push(folded);
    sections.join("\n\n")
}

#[cfg(feature = "ai")]
fn render_labels(text: &str, labels: &[AiLabel]) -> String {
    if labels.is_empty() {
        return text.to_owned();
    }

    let mut lines = Vec::new();
    for line in text.lines() {
        lines.push(line.to_owned());
        for label in labels {
            let marker = format!("<#{} ", label.id);
            if line.contains(&marker) {
                let indent = line
                    .chars()
                    .take_while(|character| matches!(character, ' ' | '\t'))
                    .collect::<String>();
                lines.push(format!("{indent}<ai: {}>", label.summary));
            }
        }
    }
    lines.join("\n")
}

#[cfg(feature = "ai")]
fn render_route(route: &AiRoute) -> String {
    let inspect = route
        .relevant_pockets
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let command = route
        .suggested_commands
        .first()
        .cloned()
        .unwrap_or_else(|| "No suggested command.".to_owned());

    format!(
        "AI route:\n  inspect: {}\n  confidence: {}\n  reason: {}\n\nSuggested next command:\n  {}",
        inspect,
        route.confidence.as_str(),
        route.reason,
        command
    )
}

#[cfg(feature = "ai")]
fn render_json_with_ai(
    response: &FoldResponse,
    ai: Option<&AiOutput>,
) -> Result<String, CodefoldError> {
    let mut value = serde_json::to_value(response).map_err(|error| CodefoldError::Render {
        message: error.to_string(),
    })?;

    if let Some(ai) = ai {
        let ai_value = serde_json::to_value(ai).map_err(|error| CodefoldError::Render {
            message: error.to_string(),
        })?;
        if let Value::Object(object) = &mut value {
            object.insert("ai".to_owned(), ai_value);
        }
    }

    serde_json::to_string_pretty(&value).map_err(|error| CodefoldError::Render {
        message: error.to_string(),
    })
}
