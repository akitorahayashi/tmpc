use crate::app;
use crate::clipboard::clipboard_from_env;
use crate::context_files::LocalContextFileStore;
use crate::error::AppError;
use crate::project_fs::current_workspace_root;

pub(crate) fn run(key: &str, force: bool) -> Result<(), AppError> {
    let workspace_root = current_workspace_root()?;
    let store = LocalContextFileStore::new(workspace_root);
    let clipboard = clipboard_from_env()?;
    let outcome = app::touch_context(key, force, &store, clipboard.as_ref())?;

    if outcome.overwritten {
        println!("✅ Context file overwritten: {}", outcome.path.display());
    } else if outcome.existed {
        println!("⚠️ Context file already exists: {}", outcome.path.display());
    } else {
        println!("✅ Context file created: {}", outcome.path.display());
    }

    Ok(())
}
