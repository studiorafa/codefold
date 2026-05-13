use std::env;

use crate::config::settings::AiSettings;
use crate::error::AiError;
use crate::provider::config::AiProvider;

pub fn apply_env(settings: &mut AiSettings) -> Result<(), AiError> {
    apply_provider(settings)?;
    apply_string("CODEFOLD_AI_MODEL", &mut settings.model);

    apply_usize(
        "CODEFOLD_AI_PACK_MAX_CHARS_PER_POCKET",
        &mut settings.pack.budget.max_chars_per_pocket,
    )?;
    apply_usize(
        "CODEFOLD_AI_PACK_MAX_TOTAL_CHARS",
        &mut settings.pack.budget.max_total_chars,
    )?;
    apply_usize(
        "CODEFOLD_AI_PACK_MAX_POCKETS",
        &mut settings.pack.budget.max_pockets,
    )?;

    apply_usize(
        "CODEFOLD_AI_ALIAS_IDENTIFIER_MIN_OCCURRENCES",
        &mut settings.pack.alias.identifier_min_occurrences,
    )?;
    apply_usize(
        "CODEFOLD_AI_ALIAS_STRING_MIN_OCCURRENCES",
        &mut settings.pack.alias.string_min_occurrences,
    )?;
    apply_usize(
        "CODEFOLD_AI_ALIAS_PATH_MIN_OCCURRENCES",
        &mut settings.pack.alias.path_min_occurrences,
    )?;
    apply_usize(
        "CODEFOLD_AI_ALIAS_LINE_MIN_OCCURRENCES",
        &mut settings.pack.alias.line_min_occurrences,
    )?;
    apply_usize(
        "CODEFOLD_AI_ALIAS_MIN_SAVING_CHARS",
        &mut settings.pack.alias.min_estimated_saving_chars,
    )?;

    apply_usize(
        "CODEFOLD_AI_PACK_MAX_CANDIDATES",
        &mut settings.pack.candidates.max_candidates,
    )?;
    apply_usize(
        "CODEFOLD_AI_ALIAS_LENGTH_ESTIMATE",
        &mut settings.pack.candidates.alias_length_estimate,
    )?;
    apply_usize(
        "CODEFOLD_AI_LONG_IDENTIFIER_MIN_CHARS",
        &mut settings.pack.candidates.long_identifier_min_chars,
    )?;
    apply_usize(
        "CODEFOLD_AI_STRING_LITERAL_MIN_CHARS",
        &mut settings.pack.candidates.string_literal_min_chars,
    )?;
    apply_usize(
        "CODEFOLD_AI_PATH_MIN_SEGMENTS",
        &mut settings.pack.candidates.path_min_segments,
    )?;
    apply_usize(
        "CODEFOLD_AI_REPEATED_LINE_MIN_CHARS",
        &mut settings.pack.candidates.repeated_line_min_chars,
    )?;

    apply_usize(
        "CODEFOLD_AI_MAX_SUMMARY_CHARS",
        &mut settings.output.max_summary_chars,
    )?;
    apply_usize(
        "CODEFOLD_AI_MAX_REASON_CHARS",
        &mut settings.output.max_reason_chars,
    )?;

    Ok(())
}

fn apply_provider(settings: &mut AiSettings) -> Result<(), AiError> {
    if let Ok(value) = env::var("CODEFOLD_AI_PROVIDER") {
        settings.provider = AiProvider::parse(&value)?;
    }
    Ok(())
}

fn apply_string(env_name: &str, target: &mut String) {
    if let Ok(value) = env::var(env_name) {
        *target = value;
    }
}

fn apply_usize(env_name: &'static str, target: &mut usize) -> Result<(), AiError> {
    let Ok(value) = env::var(env_name) else {
        return Ok(());
    };
    *target = value.parse::<usize>().map_err(|_| AiError::InvalidConfig {
        field: env_name.to_owned(),
        value,
        reason: "must be a non-negative integer".to_owned(),
    })?;
    Ok(())
}
