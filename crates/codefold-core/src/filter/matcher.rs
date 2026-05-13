use regex::Regex;

use crate::error::CodefoldError;
use crate::filter::rule::FilterRule;

#[derive(Clone, Debug)]
pub struct CompiledFilter {
    rule: FilterRule,
    regex: Option<Regex>,
}

impl CompiledFilter {
    pub fn new(rule: FilterRule) -> Result<Self, CodefoldError> {
        let regex = match &rule {
            FilterRule::Matches(pattern) | FilterRule::ExcludeMatches(pattern) => Some(
                Regex::new(pattern).map_err(|error| CodefoldError::InvalidRegex {
                    pattern: pattern.clone(),
                    reason: error.to_string(),
                })?,
            ),
            _ => None,
        };

        Ok(Self { rule, regex })
    }

    pub fn is_include(&self) -> bool {
        self.rule.is_include()
    }

    pub fn matches(&self, line: &str) -> bool {
        let trimmed = line.trim();
        match (&self.rule, &self.regex) {
            (FilterRule::Contains(value), _) | (FilterRule::ExcludeContains(value), _) => {
                trimmed.contains(value)
            }
            (FilterRule::Starts(value), _) | (FilterRule::ExcludeStarts(value), _) => {
                trimmed.starts_with(value)
            }
            (FilterRule::Ends(value), _) => trimmed.ends_with(value),
            (FilterRule::Matches(_), Some(regex))
            | (FilterRule::ExcludeMatches(_), Some(regex)) => regex.is_match(trimmed),
            _ => false,
        }
    }

    pub fn excludes(&self, line: &str) -> bool {
        !self.is_include() && self.matches(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_trimmed_lines() {
        let filter = CompiledFilter::new(FilterRule::Starts("fn ".into())).unwrap();

        assert!(filter.matches("    fn main()"));
    }

    #[test]
    fn reports_invalid_regex() {
        assert!(CompiledFilter::new(FilterRule::Matches("[".into())).is_err());
    }
}
