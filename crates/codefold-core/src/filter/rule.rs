use serde::{Deserialize, Serialize};

use crate::error::CodefoldError;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterRule {
    Contains(String),
    Starts(String),
    Ends(String),
    Matches(String),
    ExcludeContains(String),
    ExcludeStarts(String),
    ExcludeMatches(String),
}

impl FilterRule {
    pub fn validate(&self) -> Result<(), CodefoldError> {
        match self {
            Self::Matches(pattern) | Self::ExcludeMatches(pattern) => regex::Regex::new(pattern)
                .map(|_| ())
                .map_err(|error| CodefoldError::InvalidRegex {
                    pattern: pattern.clone(),
                    reason: error.to_string(),
                }),
            Self::Contains(_)
            | Self::Starts(_)
            | Self::Ends(_)
            | Self::ExcludeContains(_)
            | Self::ExcludeStarts(_) => Ok(()),
        }
    }

    pub fn is_include(&self) -> bool {
        matches!(
            self,
            Self::Contains(_) | Self::Starts(_) | Self::Ends(_) | Self::Matches(_)
        )
    }
}
