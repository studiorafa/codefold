use crate::model::source_line::SourceLine;

pub fn normalize_lines(input: &str) -> Vec<SourceLine> {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");

    normalized
        .split_terminator('\n')
        .enumerate()
        .map(|(index, text)| SourceLine::new(index + 1, text))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_mixed_line_endings() {
        let lines = normalize_lines("one\r\ntwo\rthree\n");

        assert_eq!(
            lines,
            vec![
                SourceLine::new(1, "one"),
                SourceLine::new(2, "two"),
                SourceLine::new(3, "three")
            ]
        );
    }

    #[test]
    fn empty_file_has_no_lines() {
        assert!(normalize_lines("").is_empty());
    }
}
