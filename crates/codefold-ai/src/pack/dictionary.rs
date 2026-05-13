use std::collections::BTreeMap;

use super::candidate::{AliasCandidate, CandidateKind};
use crate::config::settings::AliasSettings;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DictionaryEntry {
    pub alias: String,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dictionary {
    entries: Vec<DictionaryEntry>,
}

impl Dictionary {
    pub fn from_candidates(candidates: &[AliasCandidate], settings: &AliasSettings) -> Self {
        let mut counters: BTreeMap<CandidateKind, usize> = BTreeMap::new();
        let entries = candidates
            .iter()
            .filter(|candidate| candidate.is_worth_aliasing(settings))
            .map(|candidate| {
                let counter = counters.entry(candidate.kind).or_insert(0);
                *counter += 1;
                DictionaryEntry {
                    alias: format!("{}{}", alias_prefix(candidate.kind), counter),
                    value: candidate.value.clone(),
                }
            })
            .collect();

        Self { entries }
    }

    pub fn entries(&self) -> &[DictionaryEntry] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn render(&self) -> String {
        if self.entries.is_empty() {
            return String::new();
        }

        let mut lines = Vec::with_capacity(self.entries.len() + 1);
        lines.push("DICT:".to_owned());
        lines.extend(
            self.entries
                .iter()
                .map(|entry| format!("{}={}", entry.alias, entry.value)),
        );
        lines.join("\n")
    }
}

fn alias_prefix(kind: CandidateKind) -> &'static str {
    match kind {
        CandidateKind::String => "@s",
        CandidateKind::Identifier => "@i",
        CandidateKind::Path => "@p",
        CandidateKind::Line => "@l",
    }
}
