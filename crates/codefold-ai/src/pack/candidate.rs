#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CandidateKind {
    String,
    Identifier,
    Path,
    Line,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasCandidate {
    pub kind: CandidateKind,
    pub value: String,
    pub occurrences: usize,
    pub saving: usize,
}

impl AliasCandidate {
    pub fn is_worth_aliasing(&self, settings: &AliasSettings) -> bool {
        let min_occurrences = match self.kind {
            CandidateKind::Identifier => settings.identifier_min_occurrences,
            CandidateKind::String => settings.string_min_occurrences,
            CandidateKind::Path => settings.path_min_occurrences,
            CandidateKind::Line => settings.line_min_occurrences,
        };

        self.occurrences >= min_occurrences && self.saving >= settings.min_estimated_saving_chars
    }
}
use crate::config::settings::AliasSettings;
