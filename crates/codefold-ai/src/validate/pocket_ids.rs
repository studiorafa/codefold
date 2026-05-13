use std::collections::BTreeSet;

use codefold_core::model::pocket::Pocket;

pub fn existing_ids(pockets: &[Pocket]) -> BTreeSet<usize> {
    pockets.iter().map(|pocket| pocket.id).collect()
}

pub fn invalid_ids(ids: &[usize], pockets: &[Pocket]) -> Vec<usize> {
    let existing = existing_ids(pockets);
    ids.iter()
        .copied()
        .filter(|id| !existing.contains(id))
        .collect()
}

pub fn valid_range_message(pockets: &[Pocket]) -> String {
    let Some(max) = pockets.iter().map(|pocket| pocket.id).max() else {
        return "none".to_owned();
    };
    format!("1-{max}")
}
