use crate::config::settings::AiSettings;
use crate::error::AiError;

pub fn validate_settings(settings: &AiSettings) -> Result<(), AiError> {
    validate_min(
        "ai.pack.budget.max_chars_per_pocket",
        settings.pack.budget.max_chars_per_pocket,
        1,
    )?;
    validate_min(
        "ai.pack.budget.max_total_chars",
        settings.pack.budget.max_total_chars,
        1,
    )?;
    validate_min(
        "ai.pack.budget.max_pockets",
        settings.pack.budget.max_pockets,
        1,
    )?;
    if settings.pack.budget.max_chars_per_pocket > settings.pack.budget.max_total_chars {
        return invalid(
            "ai.pack.budget.max_chars_per_pocket",
            settings.pack.budget.max_chars_per_pocket,
            "must be <= ai.pack.budget.max_total_chars",
        );
    }

    validate_min(
        "ai.pack.alias.identifier_min_occurrences",
        settings.pack.alias.identifier_min_occurrences,
        1,
    )?;
    validate_min(
        "ai.pack.alias.string_min_occurrences",
        settings.pack.alias.string_min_occurrences,
        1,
    )?;
    validate_min(
        "ai.pack.alias.path_min_occurrences",
        settings.pack.alias.path_min_occurrences,
        1,
    )?;
    validate_min(
        "ai.pack.alias.line_min_occurrences",
        settings.pack.alias.line_min_occurrences,
        1,
    )?;
    validate_min(
        "ai.pack.candidates.max_candidates",
        settings.pack.candidates.max_candidates,
        1,
    )?;
    validate_min(
        "ai.pack.candidates.alias_length_estimate",
        settings.pack.candidates.alias_length_estimate,
        1,
    )?;
    validate_min(
        "ai.pack.candidates.long_identifier_min_chars",
        settings.pack.candidates.long_identifier_min_chars,
        4,
    )?;
    validate_min(
        "ai.pack.candidates.string_literal_min_chars",
        settings.pack.candidates.string_literal_min_chars,
        4,
    )?;
    validate_min(
        "ai.pack.candidates.path_min_segments",
        settings.pack.candidates.path_min_segments,
        2,
    )?;
    validate_min(
        "ai.pack.candidates.repeated_line_min_chars",
        settings.pack.candidates.repeated_line_min_chars,
        1,
    )?;

    validate_range(
        "ai.output.max_summary_chars",
        settings.output.max_summary_chars,
        40,
        2_000,
    )?;
    validate_range(
        "ai.output.max_reason_chars",
        settings.output.max_reason_chars,
        40,
        4_000,
    )?;

    Ok(())
}

fn validate_min(field: &'static str, value: usize, min: usize) -> Result<(), AiError> {
    if value >= min {
        return Ok(());
    }
    invalid(field, value, &format!("must be >= {min}"))
}

fn validate_range(
    field: &'static str,
    value: usize,
    min: usize,
    max: usize,
) -> Result<(), AiError> {
    if (min..=max).contains(&value) {
        return Ok(());
    }
    invalid(field, value, &format!("must be between {min} and {max}"))
}

fn invalid(field: &'static str, value: usize, reason: &str) -> Result<(), AiError> {
    Err(AiError::InvalidConfig {
        field: field.to_owned(),
        value: value.to_string(),
        reason: reason.to_owned(),
    })
}
