use serde::Deserialize;

use codefold_core::model::pocket::Pocket;

use crate::config::settings::AiOutputSettings;
use crate::error::AiError;
use crate::model::label::{AiLabel, AiLabelReport};
use crate::model::route::{AiRoute, Confidence};
use crate::validate::pocket_ids::{invalid_ids, valid_range_message};

#[derive(Deserialize)]
struct RawLabelResponse {
    labels: Vec<AiLabel>,
}

#[derive(Deserialize)]
struct RawRouteResponse {
    relevant_pockets: Vec<usize>,
    confidence: Confidence,
    reason: String,
}

pub fn validate_label_response(raw: &str, pockets: &[Pocket]) -> Result<AiLabelReport, AiError> {
    validate_label_response_with_settings(raw, pockets, &AiOutputSettings::default())
}

pub fn validate_label_response_with_settings(
    raw: &str,
    pockets: &[Pocket],
    settings: &AiOutputSettings,
) -> Result<AiLabelReport, AiError> {
    let parsed: RawLabelResponse = parse_model_json(raw)?;
    let mut warnings = Vec::new();
    let mut labels = Vec::new();

    for mut label in parsed.labels {
        let invalid = invalid_ids(&[label.id], pockets);
        if !invalid.is_empty() {
            warnings.push(format!(
                "AI selected invalid pocket IDs: {}. Valid pocket IDs are {}.",
                format_ids(&invalid),
                valid_range_message(pockets)
            ));
            continue;
        }

        label.summary = normalize_space(&label.summary);
        if label.summary.is_empty() {
            warnings.push(format!("AI label for pocket #{} was empty.", label.id));
            continue;
        }

        if label.summary.chars().count() > settings.max_summary_chars {
            label.summary = truncate_to_chars(&label.summary, settings.max_summary_chars);
            warnings.push(format!(
                "AI label for pocket #{} was truncated to {} chars.",
                label.id, settings.max_summary_chars
            ));
        }

        labels.push(label);
    }

    Ok(AiLabelReport { labels, warnings })
}

pub fn validate_route_response(
    raw: &str,
    pockets: &[Pocket],
    file: &str,
) -> Result<RouteReport, AiError> {
    validate_route_response_with_settings(raw, pockets, file, &AiOutputSettings::default())
}

pub fn validate_route_response_with_settings(
    raw: &str,
    pockets: &[Pocket],
    file: &str,
    settings: &AiOutputSettings,
) -> Result<RouteReport, AiError> {
    let parsed: RawRouteResponse = parse_model_json(raw)?;
    let mut warnings = Vec::new();
    let invalid = invalid_ids(&parsed.relevant_pockets, pockets);
    let mut relevant_pockets = parsed
        .relevant_pockets
        .into_iter()
        .filter(|id| !invalid.contains(id))
        .collect::<Vec<_>>();
    relevant_pockets.sort_unstable();
    relevant_pockets.dedup();

    if !invalid.is_empty() {
        warnings.push(format!(
            "AI selected invalid pocket IDs: {}. Valid pocket IDs are {}.",
            format_ids(&invalid),
            valid_range_message(pockets)
        ));
    }

    if relevant_pockets.is_empty() {
        warnings.push("AI route did not select any valid pockets.".to_owned());
    }

    let mut reason = normalize_space(&parsed.reason);
    if reason.chars().count() > settings.max_reason_chars {
        reason = truncate_to_chars(&reason, settings.max_reason_chars);
        warnings.push(format!(
            "AI route reason was truncated to {} chars.",
            settings.max_reason_chars
        ));
    }

    let suggested_commands = if relevant_pockets.is_empty() {
        Vec::new()
    } else {
        vec![format!(
            "codefold {} --get {}",
            file,
            relevant_pockets
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )]
    };

    Ok(RouteReport {
        route: AiRoute {
            relevant_pockets,
            confidence: parsed.confidence,
            reason,
            suggested_commands,
        },
        warnings,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteReport {
    pub route: AiRoute,
    pub warnings: Vec<String>,
}

fn normalize_space(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate_to_chars(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

fn format_ids(ids: &[usize]) -> String {
    ids.iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn parse_model_json<T: for<'de> Deserialize<'de>>(raw: &str) -> Result<T, AiError> {
    serde_json::from_str(raw)
        .or_else(|_| extract_json_object(raw).and_then(|json| serde_json::from_str(json)))
        .map_err(|_| AiError::Parse)
}

fn extract_json_object(raw: &str) -> Result<&str, serde_json::Error> {
    let trimmed = raw.trim();
    let without_fence = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .and_then(|value| value.strip_suffix("```"))
        .map(str::trim)
        .unwrap_or(trimmed);

    if let (Some(start), Some(end)) = (without_fence.find('{'), without_fence.rfind('}')) {
        if start <= end {
            return Ok(&without_fence[start..=end]);
        }
    }

    serde_json::from_str::<serde_json::Value>(without_fence).map(|_| without_fence)
}

#[cfg(test)]
mod tests {
    use codefold_core::model::source_line::SourceLine;

    use super::*;

    fn pockets() -> Vec<Pocket> {
        vec![Pocket {
            id: 1,
            line_start: 1,
            line_end: 1,
            hidden_line_start: 1,
            hidden_line_end: 1,
            lines: 1,
            chars: 4,
            indent_depth: 1,
            hidden_lines: vec![SourceLine::new(1, "body")],
        }]
    }

    #[test]
    fn accepts_valid_label_json() {
        let report = validate_label_response(
            r#"{"labels":[{"id":1,"summary":"Does work."}]}"#,
            &pockets(),
        )
        .unwrap();

        assert_eq!(report.labels[0].summary, "Does work.");
    }

    #[test]
    fn rejects_malformed_label_json() {
        assert!(validate_label_response("not json", &pockets()).is_err());
    }

    #[test]
    fn accepts_fenced_label_json() {
        let report = validate_label_response(
            "```json\n{\"labels\":[{\"id\":1,\"summary\":\"Does work.\"}]}\n```",
            &pockets(),
        )
        .unwrap();

        assert_eq!(report.labels[0].id, 1);
    }

    #[test]
    fn accepts_label_json_with_prose_wrapper() {
        let report = validate_label_response(
            "Here is the JSON:\n{\"labels\":[{\"id\":1,\"summary\":\"Does work.\"}]}\nDone.",
            &pockets(),
        )
        .unwrap();

        assert_eq!(report.labels[0].summary, "Does work.");
    }

    #[test]
    fn warns_and_drops_invalid_label_id() {
        let report = validate_label_response(
            r#"{"labels":[{"id":2,"summary":"Does work."}]}"#,
            &pockets(),
        )
        .unwrap();

        assert!(report.labels.is_empty());
        assert!(!report.warnings.is_empty());
    }

    #[test]
    fn validates_route_json() {
        let report = validate_route_response(
            r#"{"relevant_pockets":[1],"confidence":"high","reason":"Retry flow.","suggested_commands":[]}"#,
            &pockets(),
            "file.rs",
        )
        .unwrap();

        assert_eq!(report.route.confidence, Confidence::High);
        assert_eq!(
            report.route.suggested_commands,
            vec!["codefold file.rs --get 1"]
        );
    }

    #[test]
    fn rejects_invalid_confidence() {
        assert!(validate_route_response(
            r#"{"relevant_pockets":[1],"confidence":"sure","reason":"x","suggested_commands":[]}"#,
            &pockets(),
            "file.rs",
        )
        .is_err());
    }

    #[test]
    fn warns_for_empty_route() {
        let report = validate_route_response(
            r#"{"relevant_pockets":[],"confidence":"low","reason":"No clear match.","suggested_commands":[]}"#,
            &pockets(),
            "file.rs",
        )
        .unwrap();

        assert!(!report.warnings.is_empty());
    }
}
