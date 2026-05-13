use std::collections::BTreeMap;

use codefold_core::FoldResponse;
use regex::Regex;

use super::candidate::{AliasCandidate, CandidateKind};
use super::dictionary::Dictionary;
use super::render::{AiPack, AiPackedPocket};
use crate::config::settings::{AiPackBudget, AiPackSettings, CandidateSettings};

pub fn pack_response(response: &FoldResponse) -> AiPack {
    pack_response_with_settings(response, &AiPackSettings::default())
}

pub fn pack_response_with_settings(response: &FoldResponse, settings: &AiPackSettings) -> AiPack {
    pack_response_with_budget_and_settings(response, settings.budget, settings)
}

pub fn pack_response_with_budget(response: &FoldResponse, budget: AiPackBudget) -> AiPack {
    pack_response_with_budget_and_settings(
        response,
        budget,
        &AiPackSettings {
            budget,
            ..AiPackSettings::default()
        },
    )
}

fn pack_response_with_budget_and_settings(
    response: &FoldResponse,
    budget: AiPackBudget,
    settings: &AiPackSettings,
) -> AiPack {
    let mut warnings = Vec::new();
    let mut pockets = Vec::new();
    let mut total_chars = 0usize;

    for pocket in response.pockets.iter().take(budget.max_pockets) {
        let source_lines = collapse_blank_runs(
            &pocket
                .hidden_lines
                .iter()
                .map(|line| line.text.clone())
                .collect::<Vec<_>>(),
        );
        let mut packed_text = pack_lines(&source_lines, settings);
        if packed_text.chars().count() > budget.max_chars_per_pocket {
            packed_text = truncate_chars(&packed_text, budget.max_chars_per_pocket);
            warnings.push(format!(
                "AI packed pocket #{} was truncated to {} chars.",
                pocket.id, budget.max_chars_per_pocket
            ));
        }

        let packed_chars = packed_text.chars().count();
        if total_chars + packed_chars > budget.max_total_chars {
            warnings.push(format!(
                "AI labels generated for {}/{} pockets. Skipped remaining pockets due to AI input budget.",
                pockets.len(),
                response.pockets.len()
            ));
            break;
        }

        total_chars += packed_chars;
        pockets.push(AiPackedPocket {
            id: pocket.id,
            hidden_line_start: pocket.hidden_line_start,
            hidden_line_end: pocket.hidden_line_end,
            lines: pocket.lines,
            chars: pocket.chars,
            text: packed_text,
        });
    }

    if response.pockets.len() > budget.max_pockets {
        warnings.push(format!(
            "AI labels generated for {}/{} pockets. Skipped {} due to AI input budget.",
            pockets.len(),
            response.pockets.len(),
            response.pockets.len() - pockets.len()
        ));
    }

    AiPack { pockets, warnings }
}

fn pack_lines(lines: &[String], settings: &AiPackSettings) -> String {
    if lines.is_empty() {
        return String::new();
    }

    let candidates = collect_candidates(lines, &settings.candidates);
    let dictionary = Dictionary::from_candidates(&candidates, &settings.alias);
    let mut packed_lines = lines.to_vec();

    for line in packed_lines.iter_mut().skip(1) {
        for entry in dictionary.entries() {
            *line = line.replace(&entry.value, &entry.alias);
        }
    }

    if dictionary.is_empty() {
        packed_lines.join("\n")
    } else {
        format!("{}\n{}", dictionary.render(), packed_lines.join("\n"))
    }
}

fn collapse_blank_runs(lines: &[String]) -> Vec<String> {
    let mut collapsed = Vec::with_capacity(lines.len());
    let mut previous_blank = false;

    for line in lines {
        let blank = line.trim().is_empty();
        if blank && previous_blank {
            continue;
        }
        collapsed.push(line.clone());
        previous_blank = blank;
    }

    collapsed
}

fn collect_candidates(lines: &[String], settings: &CandidateSettings) -> Vec<AliasCandidate> {
    let mut counts: BTreeMap<(CandidateKind, String), usize> = BTreeMap::new();
    let path_repeats = settings.path_min_segments.saturating_sub(1);
    let patterns = [
        (
            CandidateKind::String,
            format!(
                r#""[^"\n]{{{},}}"|'[^'\n]{{{},}}'"#,
                settings.string_literal_min_chars, settings.string_literal_min_chars
            ),
        ),
        (
            CandidateKind::Path,
            format!(
                r"[A-Za-z_][A-Za-z0-9_]*(?:(?:\.|::|/)[A-Za-z_][A-Za-z0-9_]*){{{},}}",
                path_repeats
            ),
        ),
        (
            CandidateKind::Identifier,
            format!(
                r"[A-Za-z_][A-Za-z0-9_]{{{},}}",
                settings.long_identifier_min_chars.saturating_sub(1)
            ),
        ),
    ];

    for line in lines.iter().skip(1) {
        for (kind, pattern) in &patterns {
            if let Ok(regex) = Regex::new(pattern) {
                for found in regex.find_iter(line) {
                    let value = found.as_str();
                    if !is_keyword(value) {
                        *counts.entry((*kind, value.to_owned())).or_insert(0) += 1;
                    }
                }
            }
        }
        if line.trim().chars().count() >= settings.repeated_line_min_chars {
            *counts
                .entry((CandidateKind::Line, line.clone()))
                .or_insert(0) += 1;
        }
    }

    let mut candidates = counts
        .into_iter()
        .map(|((kind, value), occurrences)| {
            let alias_length = settings.alias_length_estimate;
            let dictionary_cost = value.chars().count() + alias_length + 1;
            let original_cost = occurrences * value.chars().count();
            let compressed_cost = dictionary_cost + occurrences * alias_length;
            AliasCandidate {
                kind,
                value,
                occurrences,
                saving: original_cost.saturating_sub(compressed_cost),
            }
        })
        .collect::<Vec<_>>();

    candidates.sort_by(|left, right| {
        right
            .saving
            .cmp(&left.saving)
            .then_with(|| right.value.len().cmp(&left.value.len()))
    });
    candidates.truncate(settings.max_candidates);
    candidates
}

fn is_keyword(value: &str) -> bool {
    matches!(
        value,
        "let" | "const" | "fn" | "return" | "if" | "else" | "for" | "while"
    )
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    let mut truncated = value.chars().take(max_chars).collect::<String>();
    if !truncated.ends_with('\n') {
        truncated.push('\n');
    }
    truncated.push_str("<ai-pack truncated>");
    truncated
}

#[cfg(test)]
mod tests {
    use codefold_core::model::pocket::Pocket;
    use codefold_core::model::response::FoldResponse;
    use codefold_core::model::source_line::SourceLine;

    use super::*;

    fn response_with_lines(lines: Vec<&str>) -> FoldResponse {
        FoldResponse {
            file: "fixture.rs".to_owned(),
            depth: 0,
            range: None,
            line_numbers: false,
            pockets: vec![Pocket {
                id: 1,
                line_start: 1,
                line_end: lines.len(),
                hidden_line_start: 1,
                hidden_line_end: lines.len(),
                lines: lines.len(),
                chars: lines.iter().map(|line| line.chars().count()).sum(),
                indent_depth: 1,
                hidden_lines: lines
                    .into_iter()
                    .enumerate()
                    .map(|(index, line)| SourceLine::new(index + 1, line))
                    .collect(),
            }],
            text: "<#1 lines=3 chars=1>".to_owned(),
            warnings: Vec::new(),
        }
    }

    #[test]
    fn aliases_repeated_quoted_strings() {
        let response = response_with_lines(vec![
            "anchor",
            "emit(\"payment_provider_timeout_retry_scheduled\")",
            "log(\"payment_provider_timeout_retry_scheduled\")",
        ]);

        let pack = pack_response(&response);

        assert!(pack.pockets[0].text.contains("@s1="));
        assert!(pack.pockets[0].text.contains("emit(@s1)"));
    }

    #[test]
    fn aliases_repeated_long_identifiers() {
        let response = response_with_lines(vec![
            "anchor",
            "payment_provider_timeout_retry_policy.call()",
            "payment_provider_timeout_retry_policy.next()",
            "payment_provider_timeout_retry_policy.done()",
        ]);

        let pack = pack_response(&response);

        assert!(pack.pockets[0].text.contains("@i1="));
    }

    #[test]
    fn does_not_alias_short_keywords() {
        let response = response_with_lines(vec!["anchor", "return return return return"]);

        let pack = pack_response(&response);

        assert!(!pack.pockets[0].text.contains("@i"));
    }

    #[test]
    fn preserves_anchor_line_exactly() {
        let response = response_with_lines(vec![
            "payment_provider_timeout_retry_policy anchor",
            "payment_provider_timeout_retry_policy call",
            "payment_provider_timeout_retry_policy call",
            "payment_provider_timeout_retry_policy call",
        ]);

        let pack = pack_response(&response);

        assert!(pack.pockets[0]
            .text
            .contains("payment_provider_timeout_retry_policy anchor"));
    }

    #[test]
    fn collapses_repeated_blank_lines() {
        let response = response_with_lines(vec!["anchor", "", "", "body"]);

        let pack = pack_response(&response);

        assert!(!pack.pockets[0].text.contains("\n\n\n"));
    }

    #[test]
    fn emits_budget_warning() {
        let response = response_with_lines(vec!["anchor", "01234567890123456789"]);
        let pack = pack_response_with_budget(
            &response,
            AiPackBudget {
                max_chars_per_pocket: 5,
                max_total_chars: 100,
                max_pockets: 1,
            },
        );

        assert!(!pack.warnings.is_empty());
    }
}
