use crate::error::AppError;
use std::path::PathBuf;

/// Returns the current working directory as the workspace root. Context files and
/// placeholder paths resolve relative to it; there is no upward marker search.
pub fn current_workspace_root() -> Result<PathBuf, AppError> {
    std::env::current_dir().map_err(AppError::Io)
}
