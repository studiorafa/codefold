use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::range::LineRange;
use crate::error::CodefoldError;
use crate::filter::rule::FilterRule;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldRequest {
    pub file: PathBuf,
    pub depth: usize,
    pub get_ids: BTreeSet<usize>,
    pub inline_ids: BTreeSet<usize>,
    pub filters: Vec<FilterRule>,
    pub range: Option<LineRange>,
    pub max_chars: Option<usize>,
    pub line_numbers: bool,
}

impl FoldRequest {
    pub fn new(file: impl Into<PathBuf>) -> Self {
        Self {
            file: file.into(),
            depth: 0,
            get_ids: BTreeSet::new(),
            inline_ids: BTreeSet::new(),
            filters: Vec::new(),
            range: None,
            max_chars: None,
            line_numbers: false,
        }
    }

    pub fn with_get_ids(mut self, value: &str) -> Result<Self, CodefoldError> {
        self.get_ids = parse_pocket_ids(value)?;
        Ok(self)
    }

    pub fn with_inline_ids(mut self, value: &str) -> Result<Self, CodefoldError> {
        self.inline_ids = parse_pocket_ids(value)?;
        Ok(self)
    }
}

pub fn parse_pocket_ids(value: &str) -> Result<BTreeSet<usize>, CodefoldError> {
    let mut ids = BTreeSet::new();

    for part in value.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            return Err(CodefoldError::InvalidPocketId {
                value: value.to_owned(),
            });
        }

        if let Some((start, end)) = trimmed.split_once('-') {
            let start = parse_id(value, start)?;
            let end = parse_id(value, end)?;
            if start > end {
                return Err(CodefoldError::InvalidPocketId {
                    value: value.to_owned(),
                });
            }
            ids.extend(start..=end);
        } else {
            ids.insert(parse_id(value, trimmed)?);
        }
    }

    if ids.is_empty() {
        return Err(CodefoldError::InvalidPocketId {
            value: value.to_owned(),
        });
    }

    Ok(ids)
}

fn parse_id(source: &str, value: &str) -> Result<usize, CodefoldError> {
    let value = value.trim();
    let id = value
        .parse::<usize>()
        .map_err(|_| CodefoldError::InvalidPocketId {
            value: source.to_owned(),
        })?;

    if id == 0 {
        return Err(CodefoldError::InvalidPocketId {
            value: source.to_owned(),
        });
    }

    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pocket_id_lists() {
        assert_eq!(
            parse_pocket_ids("1,3-5").unwrap(),
            BTreeSet::from([1, 3, 4, 5])
        );
        assert_eq!(
            parse_pocket_ids("1, 3 - 5").unwrap(),
            BTreeSet::from([1, 3, 4, 5])
        );
    }

    #[test]
    fn rejects_bad_pocket_ids() {
        assert!(parse_pocket_ids("0").is_err());
        assert!(parse_pocket_ids("4-2").is_err());
        assert!(parse_pocket_ids("a").is_err());
    }
}
