pub mod analysis;
pub mod error;
pub mod filter;
pub mod fold;
pub mod input;
pub mod model;
pub mod render;

pub use error::CodefoldError;
pub use fold::engine::fold_file;
pub use model::request::FoldRequest;
pub use model::response::FoldResponse;
