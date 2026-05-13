use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::source_line::SourceLine;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFile {
    pub path: PathBuf,
    pub lines: Vec<SourceLine>,
}

impl SourceFile {
    pub fn new(path: impl Into<PathBuf>, lines: Vec<SourceLine>) -> Self {
        Self {
            path: path.into(),
            lines,
        }
    }
}
