use crate::analysis::line_depth::LineDepth;
use crate::model::pocket::Pocket;
use crate::model::source_line::SourceLine;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoldItem {
    Line(SourceLine),
    PocketMarker(Pocket),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldPlan {
    pub items: Vec<FoldItem>,
    pub pockets: Vec<Pocket>,
}

pub fn plan_fold(lines: &[LineDepth], visible_depth: usize) -> FoldPlan {
    let mut items = Vec::new();
    let mut pockets = Vec::new();
    let mut index = 0;

    while index < lines.len() {
        let line = &lines[index];
        if line.depth <= visible_depth {
            items.push(FoldItem::Line(line.line.clone()));
            index += 1;
            continue;
        }

        let start = index;
        let hidden_depth = line.depth;
        while index < lines.len() && lines[index].depth > visible_depth {
            index += 1;
        }

        let pocket = create_pocket(pockets.len() + 1, &lines[start..index], hidden_depth);
        items.push(FoldItem::PocketMarker(pocket.clone()));
        pockets.push(pocket);
    }

    FoldPlan { items, pockets }
}

pub fn reindex_pockets(items: &[FoldItem]) -> FoldPlan {
    let mut reindexed_items = Vec::with_capacity(items.len());
    let mut pockets = Vec::new();

    for item in items {
        match item {
            FoldItem::Line(line) => reindexed_items.push(FoldItem::Line(line.clone())),
            FoldItem::PocketMarker(pocket) => {
                let mut pocket = pocket.clone();
                pocket.id = pockets.len() + 1;
                reindexed_items.push(FoldItem::PocketMarker(pocket.clone()));
                pockets.push(pocket);
            }
        }
    }

    FoldPlan {
        items: reindexed_items,
        pockets,
    }
}

fn create_pocket(id: usize, lines: &[LineDepth], indent_depth: usize) -> Pocket {
    let hidden_lines: Vec<_> = lines.iter().map(|line| line.line.clone()).collect();
    let chars = hidden_lines.iter().map(SourceLine::chars).sum();
    let hidden_line_start = hidden_lines.first().map(|line| line.number).unwrap_or(0);
    let hidden_line_end = hidden_lines.last().map(|line| line.number).unwrap_or(0);

    Pocket {
        id,
        line_start: hidden_line_start,
        line_end: hidden_line_end,
        hidden_line_start,
        hidden_line_end,
        lines: hidden_lines.len(),
        chars,
        indent_depth,
        hidden_lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_pockets_for_deeper_contiguous_regions() {
        let lines = vec![
            LineDepth::new(SourceLine::new(1, "root"), 0, 0),
            LineDepth::new(SourceLine::new(2, "  child"), 2, 1),
            LineDepth::new(SourceLine::new(3, "root"), 0, 0),
        ];

        let plan = plan_fold(&lines, 0);

        assert_eq!(plan.pockets.len(), 1);
        assert_eq!(plan.pockets[0].hidden_line_start, 2);
        assert_eq!(plan.items.len(), 3);
    }

    #[test]
    fn reindexes_visible_pockets_after_filtering() {
        let first = create_pocket(1, &[LineDepth::new(SourceLine::new(2, "  first"), 2, 1)], 1);
        let second = create_pocket(
            2,
            &[LineDepth::new(SourceLine::new(4, "  second"), 2, 1)],
            1,
        );
        let items = vec![
            FoldItem::PocketMarker(second),
            FoldItem::PocketMarker(first),
        ];

        let plan = reindex_pockets(&items);

        assert_eq!(
            plan.pockets
                .iter()
                .map(|pocket| pocket.id)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert!(matches!(&plan.items[0], FoldItem::PocketMarker(pocket) if pocket.id == 1));
    }
}
