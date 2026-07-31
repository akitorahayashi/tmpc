use std::path::PathBuf;

use crate::error::AppError;
use crate::project_fs::SafePath;

#[derive(Debug, Clone)]
pub struct ContextWriteOutcome {
    pub path: PathBuf,
    pub existed: bool,
    pub overwritten: bool,
}

pub trait ContextFileStore {
    /// Reports whether a context file already exists, without creating anything.
    /// Callers use this to decide whether a write will happen before acquiring
    /// contents, so a skipped write never has side effects.
    fn context_file_exists(&self, relative_path: &SafePath) -> Result<bool, AppError>;

    /// Writes `contents` to the context file. When `force` is false and the file
    /// already exists, nothing is written and the returned outcome reports
    /// `existed = true, overwritten = false`. The file (and the `.tmp` directory
    /// and its `.gitignore`) are created only on the write path, so a caller that
    /// never reaches this method leaves no artifact behind.
    fn write_context_file(
        &self,
        relative_path: &SafePath,
        contents: &str,
        force: bool,
    ) -> Result<ContextWriteOutcome, AppError>;

    fn read_context_contents(&self, relative_path: &SafePath) -> Result<String, AppError>;
    fn remove_context_root(&self) -> Result<bool, AppError>;
    fn remove_context_file(&self, relative_path: &SafePath) -> Result<PathBuf, AppError>;
}
