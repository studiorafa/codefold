pub fn apply_max_chars(text: String, max_chars: Option<usize>) -> String {
    let Some(max_chars) = max_chars else {
        return text;
    };

    if text.chars().count() <= max_chars {
        return text;
    }

    let mut truncated: String = text.chars().take(max_chars).collect();
    if !truncated.is_empty() && !truncated.ends_with('\n') {
        truncated.push('\n');
    }
    truncated.push_str(&format!("<output truncated max-chars={max_chars}>"));
    truncated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_truncation_marker() {
        let text = apply_max_chars("abcdef".to_owned(), Some(3));

        assert_eq!(text, "abc\n<output truncated max-chars=3>");
    }

    #[test]
    fn does_not_prefix_empty_truncation_with_blank_line() {
        let text = apply_max_chars("abcdef".to_owned(), Some(0));

        assert_eq!(text, "<output truncated max-chars=0>");
    }
}
