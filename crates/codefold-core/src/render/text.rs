use std::collections::BTreeSet;

use crate::error::CodefoldError;
use crate::fold::planner::FoldItem;
use crate::fold::pocket_map::PocketMap;
use crate::model::pocket::Pocket;
use crate::render::budget::apply_max_chars;

pub fn render_folded_text(
    items: &[FoldItem],
    inline_ids: &BTreeSet<usize>,
    line_numbers: bool,
    max_chars: Option<usize>,
) -> Result<String, CodefoldError> {
    let mut lines = Vec::new();

    for item in items {
        match item {
            FoldItem::Line(line) => {
                lines.push(render_source_line(line.number, &line.text, line_numbers));
            }
            FoldItem::PocketMarker(pocket) if inline_ids.contains(&pocket.id) => {
                for hidden_line in &pocket.hidden_lines {
                    lines.push(render_source_line(
                        hidden_line.number,
                        &hidden_line.text,
                        line_numbers,
                    ));
                }
            }
            FoldItem::PocketMarker(pocket) => {
                lines.push(render_pocket_marker(pocket, line_numbers));
            }
        }
    }

    Ok(apply_max_chars(lines.join("\n"), max_chars))
}

pub fn render_get_text(
    pockets: &[Pocket],
    ids: &BTreeSet<usize>,
    max_chars: Option<usize>,
) -> Result<String, CodefoldError> {
    let map = PocketMap::from_pockets(pockets);
    let mut chunks = Vec::new();

    for id in ids {
        let pocket = map
            .get(*id)
            .ok_or(CodefoldError::UnknownPocketId { id: *id })?;
        chunks.push(pocket.hidden_text());
    }

    Ok(apply_max_chars(chunks.join("\n"), max_chars))
}

fn render_source_line(number: usize, text: &str, line_numbers: bool) -> String {
    if line_numbers {
        format!("{number} {text}")
    } else {
        text.to_owned()
    }
}

fn render_pocket_marker(pocket: &Pocket, line_numbers: bool) -> String {
    let indent = pocket
        .hidden_lines
        .first()
        .map(|line| leading_whitespace(&line.text))
        .unwrap_or_default();
    let marker = format!("{indent}{}", pocket.marker());

    if line_numbers {
        format!("{} {}", pocket.hidden_line_start, marker)
    } else {
        marker
    }
}

fn leading_whitespace(text: &str) -> String {
    text.chars()
        .take_while(|character| matches!(character, ' ' | '\t'))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::fold::planner::FoldItem;
    use crate::model::source_line::SourceLine;

    #[test]
    fn expands_inline_pocket() {
        let pocket = Pocket {
            id: 1,
            line_start: 2,
            line_end: 2,
            hidden_line_start: 2,
            hidden_line_end: 2,
            lines: 1,
            chars: 6,
            indent_depth: 1,
            hidden_lines: vec![SourceLine::new(2, "  body")],
        };
        let items = vec![
            FoldItem::Line(SourceLine::new(1, "root")),
            FoldItem::PocketMarker(pocket),
        ];

        let text = render_folded_text(&items, &BTreeSet::from([1]), false, None).unwrap();

        assert_eq!(text, "root\n  body");
    }
}
