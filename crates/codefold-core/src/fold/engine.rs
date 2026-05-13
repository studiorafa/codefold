use crate::analysis::indentation::analyze_indentation;
use crate::error::CodefoldError;
use crate::filter::pipeline::apply_filters;
use crate::fold::planner::{plan_fold, reindex_pockets};
use crate::input::reader::read_source_file;
use crate::model::pocket::Pocket;
use crate::model::request::FoldRequest;
use crate::model::response::FoldResponse;
use crate::render::text::{render_folded_text, render_get_text};

pub fn fold_file(request: &FoldRequest) -> Result<FoldResponse, CodefoldError> {
    for rule in &request.filters {
        rule.validate()?;
    }

    let source_file = read_source_file(&request.file)?;
    validate_range(request, source_file.lines.len())?;
    let analyzed = analyze_indentation(&source_file.lines);
    let selected_lines = match request.range {
        Some(range) => analyzed
            .into_iter()
            .filter(|line| range.contains(line.line.number))
            .collect(),
        None => analyzed,
    };
    let plan = plan_fold(&selected_lines, request.depth);
    let filtered_items = apply_filters(&plan.items, &request.filters)?;
    let filtered_plan = reindex_pockets(&filtered_items);

    validate_ids(&filtered_plan.pockets, request.inline_ids.iter().copied())?;
    validate_ids(&filtered_plan.pockets, request.get_ids.iter().copied())?;

    let text = if request.get_ids.is_empty() {
        render_folded_text(
            &filtered_plan.items,
            &request.inline_ids,
            request.line_numbers,
            request.max_chars,
        )?
    } else {
        render_get_text(&filtered_plan.pockets, &request.get_ids, request.max_chars)?
    };

    Ok(FoldResponse {
        file: source_file.path.display().to_string(),
        depth: request.depth,
        range: request.range,
        line_numbers: request.line_numbers,
        pockets: filtered_plan.pockets,
        text,
        warnings: Vec::new(),
    })
}

fn validate_range(request: &FoldRequest, line_count: usize) -> Result<(), CodefoldError> {
    let Some(range) = request.range else {
        return Ok(());
    };

    if range.end <= line_count {
        return Ok(());
    }

    Err(CodefoldError::InvalidRange {
        value: format!("{}:{}", range.start, range.end),
        reason: format!("file has {line_count} lines"),
    })
}

fn validate_ids(pockets: &[Pocket], ids: impl Iterator<Item = usize>) -> Result<(), CodefoldError> {
    for id in ids {
        if !pockets.iter().any(|pocket| pocket.id == id) {
            return Err(CodefoldError::UnknownPocketId { id });
        }
    }
    Ok(())
}
