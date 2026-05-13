use crate::error::CodefoldError;
use crate::model::response::FoldResponse;

pub fn render_json(response: &FoldResponse) -> Result<String, CodefoldError> {
    serde_json::to_string_pretty(response).map_err(|error| CodefoldError::Render {
        message: error.to_string(),
    })
}
