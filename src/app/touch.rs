use crate::clipboard::Clipboard;
use crate::context_files::resolve_validated_context_path;
use crate::context_files::ContextFileStore;
use crate::error::AppError;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct TouchOutcome {
    pub key: String,
    pub path: PathBuf,
    pub existed: bool,
    pub overwritten: bool,
}

pub fn execute(
    key: &str,
    force: bool,
    store: &dyn ContextFileStore,
    clipboard: &dyn Clipboard,
) -> Result<TouchOutcome, AppError> {
    let relative_path = resolve_validated_context_path(key)?;

    // Read the clipboard only when a write will actually happen. This keeps a
    // skipped "already exists" touch independent of the clipboard, and ensures a
    // paste failure leaves no file behind (the file is created inside the store's
    // write path, which is never reached when the paste fails).
    let will_write = force || !store.context_file_exists(&relative_path)?;
    let contents = if will_write { clipboard.paste()? } else { String::new() };
    let outcome = store.write_context_file(&relative_path, &contents, force)?;

    Ok(TouchOutcome {
        key: key.to_string(),
        path: outcome.path,
        existed: outcome.existed,
        overwritten: outcome.overwritten,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clipboard::InMemoryClipboard;
    use crate::context_files::ContextFileStore;
    use crate::context_files::InMemoryContextStore;

    struct FailingClipboard;

    impl Clipboard for FailingClipboard {
        fn copy(&self, _text: &str) -> Result<(), AppError> {
            Ok(())
        }

        fn paste(&self) -> Result<String, AppError> {
            Err(AppError::ClipboardError(crate::error::ClipboardError::Other(
                "paste failed".to_string(),
            )))
        }
    }

    #[test]
    fn execute_creates_context_file_with_clipboard_content() {
        let store = InMemoryContextStore::default();
        let clipboard = InMemoryClipboard::default();
        clipboard.set_contents("fresh content");

        let outcome = execute("tk", false, &store, &clipboard).expect("touch should succeed");
        assert_eq!(outcome.key, "tk");
        assert!(!outcome.existed);
        assert!(!outcome.overwritten);
        assert!(outcome.path.ends_with(".tmp/tasks.md"));

        let content =
            store.read_context_contents(&resolve_validated_context_path("tk").unwrap()).unwrap();
        assert_eq!(content, "fresh content");
    }

    #[test]
    fn execute_reports_existing_file_and_force_overwrite() {
        let store = InMemoryContextStore::default();
        let clipboard = InMemoryClipboard::default();
        clipboard.set_contents("initial");
        execute("tk", false, &store, &clipboard).unwrap();

        clipboard.set_contents("updated");
        let skipped = execute("tk", false, &store, &clipboard).unwrap();
        assert!(skipped.existed);
        assert!(!skipped.overwritten);
        assert_eq!(
            store.read_context_contents(&resolve_validated_context_path("tk").unwrap()).unwrap(),
            "initial"
        );

        let forced = execute("tk", true, &store, &clipboard).unwrap();
        assert!(forced.existed);
        assert!(forced.overwritten);
        assert_eq!(
            store.read_context_contents(&resolve_validated_context_path("tk").unwrap()).unwrap(),
            "updated"
        );
    }

    #[test]
    fn execute_leaves_no_file_when_paste_fails() {
        let store = InMemoryContextStore::default();
        let clipboard = FailingClipboard;

        let result = execute("tk", false, &store, &clipboard);
        assert!(result.is_err());

        let relative_path = resolve_validated_context_path("tk").unwrap();
        assert!(!store.context_file_exists(&relative_path).unwrap());
    }
}
