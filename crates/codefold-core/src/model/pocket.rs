use serde::{Deserialize, Serialize};

use super::source_line::SourceLine;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pocket {
    pub id: usize,
    pub line_start: usize,
    pub line_end: usize,
    pub hidden_line_start: usize,
    pub hidden_line_end: usize,
    pub lines: usize,
    pub chars: usize,
    pub indent_depth: usize,
    #[serde(skip)]
    pub hidden_lines: Vec<SourceLine>,
}

impl Pocket {
    pub fn marker(&self) -> String {
        format!("<#{} lines={} chars={}>", self.id, self.lines, self.chars)
    }

    pub fn hidden_text(&self) -> String {
        self.hidden_lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}
