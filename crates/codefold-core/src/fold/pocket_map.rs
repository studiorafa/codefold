use std::collections::BTreeMap;

use crate::model::pocket::Pocket;

#[derive(Clone, Debug, Default)]
pub struct PocketMap {
    pockets: BTreeMap<usize, Pocket>,
}

impl PocketMap {
    pub fn from_pockets(pockets: &[Pocket]) -> Self {
        Self {
            pockets: pockets
                .iter()
                .cloned()
                .map(|pocket| (pocket.id, pocket))
                .collect(),
        }
    }

    pub fn get(&self, id: usize) -> Option<&Pocket> {
        self.pockets.get(&id)
    }
}
