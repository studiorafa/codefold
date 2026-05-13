use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiLabel {
    pub id: usize,
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiLabelReport {
    pub labels: Vec<AiLabel>,
    pub warnings: Vec<String>,
}
