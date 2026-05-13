use serde::{Deserialize, Serialize};

use crate::config::defaults::*;
use crate::provider::config::AiProvider;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiSettings {
    pub provider: AiProvider,
    pub model: String,
    pub pack: AiPackSettings,
    pub output: AiOutputSettings,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            provider: AiProvider::Gemini,
            model: DEFAULT_MODEL.to_owned(),
            pack: AiPackSettings::default(),
            output: AiOutputSettings::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiPackSettings {
    pub budget: AiPackBudget,
    pub alias: AliasSettings,
    pub candidates: CandidateSettings,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiPackBudget {
    pub max_chars_per_pocket: usize,
    pub max_total_chars: usize,
    pub max_pockets: usize,
}

impl Default for AiPackBudget {
    fn default() -> Self {
        Self {
            max_chars_per_pocket: DEFAULT_MAX_CHARS_PER_POCKET,
            max_total_chars: DEFAULT_MAX_TOTAL_CHARS,
            max_pockets: DEFAULT_MAX_POCKETS,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AliasSettings {
    pub identifier_min_occurrences: usize,
    pub string_min_occurrences: usize,
    pub path_min_occurrences: usize,
    pub line_min_occurrences: usize,
    pub min_estimated_saving_chars: usize,
}

impl Default for AliasSettings {
    fn default() -> Self {
        Self {
            identifier_min_occurrences: DEFAULT_IDENTIFIER_MIN_OCCURRENCES,
            string_min_occurrences: DEFAULT_STRING_MIN_OCCURRENCES,
            path_min_occurrences: DEFAULT_PATH_MIN_OCCURRENCES,
            line_min_occurrences: DEFAULT_LINE_MIN_OCCURRENCES,
            min_estimated_saving_chars: DEFAULT_MIN_ESTIMATED_SAVING_CHARS,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateSettings {
    pub max_candidates: usize,
    pub alias_length_estimate: usize,
    pub long_identifier_min_chars: usize,
    pub string_literal_min_chars: usize,
    pub path_min_segments: usize,
    pub repeated_line_min_chars: usize,
}

impl Default for CandidateSettings {
    fn default() -> Self {
        Self {
            max_candidates: DEFAULT_MAX_CANDIDATES,
            alias_length_estimate: DEFAULT_ALIAS_LENGTH_ESTIMATE,
            long_identifier_min_chars: DEFAULT_LONG_IDENTIFIER_MIN_CHARS,
            string_literal_min_chars: DEFAULT_STRING_LITERAL_MIN_CHARS,
            path_min_segments: DEFAULT_PATH_MIN_SEGMENTS,
            repeated_line_min_chars: DEFAULT_REPEATED_LINE_MIN_CHARS,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiOutputSettings {
    pub max_summary_chars: usize,
    pub max_reason_chars: usize,
}

impl Default for AiOutputSettings {
    fn default() -> Self {
        Self {
            max_summary_chars: DEFAULT_MAX_SUMMARY_CHARS,
            max_reason_chars: DEFAULT_MAX_REASON_CHARS,
        }
    }
}
