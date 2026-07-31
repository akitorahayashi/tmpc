use crate::app;
use crate::app::CleanOutcome;
use crate::context_files::LocalContextFileStore;
use crate::error::AppError;
use crate::project_fs::current_workspace_root;

pub(crate) fn run(key: Option<String>) -> Result<(), AppError> {
    let workspace_root = current_workspace_root()?;
    let store = LocalContextFileStore::new(workspace_root);
    let message = match app::clean_context(key, &store)? {
        CleanOutcome::ClearedRoot => "Cleared .tmp directory contents".to_string(),
        CleanOutcome::RootMissing => ".tmp directory not found".to_string(),
        CleanOutcome::RemovedFile(path) => format!("Removed {}", path.display()),
    };
    println!("✅ {message}");
    Ok(())
}
