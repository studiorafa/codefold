use codefold_core::model::pocket::Pocket;

use super::label::AiLabel;
use crate::pack::render::AiPack;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelAiRequest {
    pub pack: AiPack,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskAiRequest {
    pub file: String,
    pub folded_text: String,
    pub pockets: Vec<Pocket>,
    pub question: String,
    pub labels: Vec<AiLabel>,
}
