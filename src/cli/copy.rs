use crate::app;
use crate::clipboard::clipboard_from_env;
use crate::error::AppError;
use crate::project_fs::{current_workspace_root, LocalWorkspaceFileReader};
use crate::snippets::FilesystemSnippetCatalog;

pub(crate) fn run(snippet: &str) -> Result<(), AppError> {
    let storage = FilesystemSnippetCatalog::from_env()?;
    let clipboard = clipboard_from_env()?;
    let workspace_reader = LocalWorkspaceFileReader::new(current_workspace_root()?);
    let outcome = app::copy_snippet(snippet, &storage, clipboard.as_ref(), &workspace_reader)?;

    println!(
        "✅ Copied '{}' from {} -> {}",
        outcome.snippet,
        outcome.relative_path,
        outcome.absolute_path.display()
    );
    Ok(())
}
