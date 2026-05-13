use std::collections::BTreeSet;

use super::line_depth::LineDepth;
use crate::model::source_line::SourceLine;

const TAB_WIDTH: usize = 4;

pub fn analyze_indentation(lines: &[SourceLine]) -> Vec<LineDepth> {
    let widths = nonblank_widths(lines);

    lines
        .iter()
        .cloned()
        .scan(0, |last_nonblank_width, line| {
            let columns = if line.is_blank() {
                *last_nonblank_width
            } else {
                let columns = indentation_columns(&line.text);
                *last_nonblank_width = columns;
                columns
            };

            let depth = widths.iter().take_while(|width| **width < columns).count();
            Some(LineDepth::new(line, columns, depth))
        })
        .collect()
}

fn nonblank_widths(lines: &[SourceLine]) -> BTreeSet<usize> {
    lines
        .iter()
        .filter(|line| !line.is_blank())
        .map(|line| indentation_columns(&line.text))
        .collect()
}

pub fn indentation_columns(text: &str) -> usize {
    text.chars()
        .take_while(|character| matches!(character, ' ' | '\t'))
        .fold(0, |columns, character| {
            if character == '\t' {
                columns + (TAB_WIDTH - (columns % TAB_WIDTH))
            } else {
                columns + 1
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzes_depth_by_unique_indents() {
        let lines = vec![
            SourceLine::new(1, "root"),
            SourceLine::new(2, "  child"),
            SourceLine::new(3, "    grandchild"),
            SourceLine::new(4, "root"),
        ];

        let depths: Vec<_> = analyze_indentation(&lines)
            .into_iter()
            .map(|line| line.depth)
            .collect();

        assert_eq!(depths, vec![0, 1, 2, 0]);
    }

    #[test]
    fn blank_lines_inherit_previous_indent() {
        let lines = vec![
            SourceLine::new(1, "root"),
            SourceLine::new(2, "  child"),
            SourceLine::new(3, ""),
        ];

        let depths: Vec<_> = analyze_indentation(&lines)
            .into_iter()
            .map(|line| line.depth)
            .collect();

        assert_eq!(depths, vec![0, 1, 1]);
    }
}
