use crate::model::source_line::SourceLine;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineDepth {
    pub line: SourceLine,
    pub columns: usize,
    pub depth: usize,
}

impl LineDepth {
    pub fn new(line: SourceLine, columns: usize, depth: usize) -> Self {
        Self {
            line,
            columns,
            depth,
        }
    }
}
