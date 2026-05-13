use serde::{Deserialize, Serialize};

use super::pocket::Pocket;
use super::range::LineRange;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldResponse {
    pub file: String,
    pub depth: usize,
    pub range: Option<LineRange>,
    pub line_numbers: bool,
    pub pockets: Vec<Pocket>,
    pub text: String,
    pub warnings: Vec<String>,
}
