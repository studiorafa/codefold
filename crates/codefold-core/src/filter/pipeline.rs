use crate::error::CodefoldError;
use crate::filter::matcher::CompiledFilter;
use crate::filter::rule::FilterRule;
use crate::fold::planner::FoldItem;
use crate::model::pocket::Pocket;
use crate::model::source_line::SourceLine;

#[derive(Clone, Debug, PartialEq, Eq)]
struct FoldSegment {
    line: Option<SourceLine>,
    pockets: Vec<Pocket>,
}

pub fn apply_filters(
    items: &[FoldItem],
    rules: &[FilterRule],
) -> Result<Vec<FoldItem>, CodefoldError> {
    if rules.is_empty() {
        return Ok(items.to_vec());
    }

    let filters = rules
        .iter()
        .cloned()
        .map(CompiledFilter::new)
        .collect::<Result<Vec<_>, _>>()?;
    let segments = collect_segments(items);

    Ok(segments
        .into_iter()
        .filter(|segment| segment_matches(segment, &filters))
        .flat_map(segment_items)
        .collect())
}

fn collect_segments(items: &[FoldItem]) -> Vec<FoldSegment> {
    let mut segments = Vec::new();
    let mut current: Option<FoldSegment> = None;

    for item in items {
        match item {
            FoldItem::Line(line) => {
                if let Some(segment) = current.take() {
                    segments.push(segment);
                }
                current = Some(FoldSegment {
                    line: Some(line.clone()),
                    pockets: Vec::new(),
                });
            }
            FoldItem::PocketMarker(pocket) => {
                if let Some(segment) = &mut current {
                    segment.pockets.push(pocket.clone());
                } else {
                    segments.push(FoldSegment {
                        line: None,
                        pockets: vec![pocket.clone()],
                    });
                }
            }
        }
    }

    if let Some(segment) = current {
        segments.push(segment);
    }

    segments
}

fn segment_matches(segment: &FoldSegment, filters: &[CompiledFilter]) -> bool {
    let lines = segment.lines();
    let has_include_filter = filters.iter().any(CompiledFilter::is_include);
    let included = !has_include_filter
        || filters
            .iter()
            .any(|filter| filter.is_include() && lines.iter().any(|line| filter.matches(line)));
    let excluded = filters
        .iter()
        .any(|filter| lines.iter().any(|line| filter.excludes(line)));

    included && !excluded
}

fn segment_items(segment: FoldSegment) -> Vec<FoldItem> {
    let mut items = Vec::with_capacity(segment.pockets.len() + 1);
    if let Some(line) = segment.line {
        items.push(FoldItem::Line(line));
    }
    items.extend(segment.pockets.into_iter().map(FoldItem::PocketMarker));
    items
}

impl FoldSegment {
    fn lines(&self) -> Vec<&str> {
        self.line
            .iter()
            .map(|line| line.text.as_str())
            .chain(
                self.pockets
                    .iter()
                    .flat_map(|pocket| pocket.hidden_lines.iter().map(|line| line.text.as_str())),
            )
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pocket(id: usize) -> Pocket {
        Pocket {
            id,
            line_start: 2,
            line_end: 2,
            hidden_line_start: 2,
            hidden_line_end: 2,
            lines: 1,
            chars: 5,
            indent_depth: 1,
            hidden_lines: vec![SourceLine::new(2, "  body")],
        }
    }

    #[test]
    fn keeps_pocket_attached_to_matching_parent_line() {
        let items = vec![
            FoldItem::Line(SourceLine::new(1, "function one()")),
            FoldItem::PocketMarker(pocket(1)),
            FoldItem::Line(SourceLine::new(3, "end")),
        ];

        let filtered = apply_filters(&items, &[FilterRule::Starts("function".into())]).unwrap();

        assert_eq!(filtered.len(), 2);
        assert!(matches!(filtered[1], FoldItem::PocketMarker(_)));
    }

    #[test]
    fn include_filters_match_hidden_pocket_lines() {
        let items = vec![
            FoldItem::Line(SourceLine::new(1, "function one()")),
            FoldItem::PocketMarker(pocket(1)),
        ];

        let filtered = apply_filters(&items, &[FilterRule::Contains("body".into())]).unwrap();

        assert_eq!(filtered.len(), 2);
        assert!(matches!(filtered[0], FoldItem::Line(_)));
        assert!(matches!(filtered[1], FoldItem::PocketMarker(_)));
    }

    #[test]
    fn include_filters_keep_leading_pocket_without_synthetic_blank_line() {
        let items = vec![FoldItem::PocketMarker(pocket(1))];

        let filtered = apply_filters(&items, &[FilterRule::Contains("body".into())]).unwrap();

        assert_eq!(filtered.len(), 1);
        assert!(matches!(filtered[0], FoldItem::PocketMarker(_)));
    }

    #[test]
    fn exclude_filters_match_hidden_pocket_lines() {
        let items = vec![
            FoldItem::Line(SourceLine::new(1, "function one()")),
            FoldItem::PocketMarker(pocket(1)),
        ];

        let filtered =
            apply_filters(&items, &[FilterRule::ExcludeContains("body".into())]).unwrap();

        assert!(filtered.is_empty());
    }
}
