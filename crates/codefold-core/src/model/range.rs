use serde::{Deserialize, Serialize};

use crate::error::CodefoldError;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineRange {
    pub start: usize,
    pub end: usize,
}

impl LineRange {
    pub fn parse(value: &str) -> Result<Self, CodefoldError> {
        let (start, end) = value
            .split_once(':')
            .ok_or_else(|| CodefoldError::InvalidRange {
                value: value.to_owned(),
                reason: "expected start:end".to_owned(),
            })?;
        let start = parse_line_number(value, start.trim())?;
        let end = parse_line_number(value, end.trim())?;

        if start > end {
            return Err(CodefoldError::InvalidRange {
                value: value.to_owned(),
                reason: "start must be less than or equal to end".to_owned(),
            });
        }

        Ok(Self { start, end })
    }

    pub fn contains(self, line_number: usize) -> bool {
        self.start <= line_number && line_number <= self.end
    }
}

fn parse_line_number(source: &str, value: &str) -> Result<usize, CodefoldError> {
    let parsed = value
        .parse::<usize>()
        .map_err(|_| CodefoldError::InvalidRange {
            value: source.to_owned(),
            reason: "line numbers must be positive integers".to_owned(),
        })?;

    if parsed == 0 {
        return Err(CodefoldError::InvalidRange {
            value: source.to_owned(),
            reason: "line numbers are 1-based".to_owned(),
        });
    }

    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_inclusive_range() {
        assert_eq!(
            LineRange::parse("2:5").unwrap(),
            LineRange { start: 2, end: 5 }
        );
        assert_eq!(
            LineRange::parse("2 : 5").unwrap(),
            LineRange { start: 2, end: 5 }
        );
    }

    #[test]
    fn rejects_invalid_range() {
        assert!(LineRange::parse("5:2").is_err());
        assert!(LineRange::parse("0:2").is_err());
        assert!(LineRange::parse("bad").is_err());
    }
}
