use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CodefoldError {
    #[error("failed to read file {path}: {source}")]
    FileRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("file is not valid UTF-8: {path}")]
    InvalidUtf8 { path: PathBuf },
    #[error("invalid range {value}: {reason}")]
    InvalidRange { value: String, reason: String },
    #[error("invalid regex {pattern}: {reason}")]
    InvalidRegex { pattern: String, reason: String },
    #[error("invalid pocket id: {value}")]
    InvalidPocketId { value: String },
    #[error("unknown pocket id: {id}")]
    UnknownPocketId { id: usize },
    #[error("render error: {message}")]
    Render { message: String },
}
