use std::fs;
use std::path::Path;

use crate::error::CodefoldError;
use crate::input::normalization::normalize_lines;
use crate::model::source_file::SourceFile;

pub fn read_source_file(path: &Path) -> Result<SourceFile, CodefoldError> {
    let bytes = fs::read(path).map_err(|source| CodefoldError::FileRead {
        path: path.to_path_buf(),
        source,
    })?;
    let text = String::from_utf8(bytes).map_err(|_| CodefoldError::InvalidUtf8 {
        path: path.to_path_buf(),
    })?;

    Ok(SourceFile::new(path, normalize_lines(&text)))
}
