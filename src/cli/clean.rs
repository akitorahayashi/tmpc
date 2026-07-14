use crate::app;
use crate::context_files::LocalContextFileStore;
use crate::error::AppError;
use crate::project_fs::current_workspace_root;

pub(crate) fn run(key: Option<String>) -> Result<(), AppError> {
    let workspace_root = current_workspace_root()?;
    let store = LocalContextFileStore::new(workspace_root);
    let outcome = app::clean_context(key, &store)?;
    println!("✅ {}", outcome.message);
    Ok(())
}
