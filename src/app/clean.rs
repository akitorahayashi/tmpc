use crate::context_files::resolve_validated_context_path;
use crate::context_files::ContextFileStore;
use crate::error::AppError;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum CleanOutcome {
    ClearedRoot,
    RootMissing,
    RemovedFile(PathBuf),
}

pub fn execute(
    key: Option<String>,
    store: &dyn ContextFileStore,
) -> Result<CleanOutcome, AppError> {
    match key {
        None => {
            if store.remove_context_root()? {
                Ok(CleanOutcome::ClearedRoot)
            } else {
                Ok(CleanOutcome::RootMissing)
            }
        }
        Some(key) => {
            let relative_path = resolve_validated_context_path(&key)?;
            let target_path = store.remove_context_file(&relative_path)?;
            Ok(CleanOutcome::RemovedFile(target_path))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context_files::ContextFileStore;
    use crate::context_files::InMemoryContextStore;

    #[test]
    fn execute_clears_root_when_no_key_is_provided() {
        let store = InMemoryContextStore::default();
        let safe_path = resolve_validated_context_path("tk").unwrap();
        store.write_context_file(&safe_path, "content", false).unwrap();

        let outcome = execute(None, &store).expect("clean command should succeed");
        assert!(matches!(outcome, CleanOutcome::ClearedRoot));
    }

    #[test]
    fn execute_reports_missing_root_when_nothing_to_clear() {
        let store = InMemoryContextStore::default();

        let outcome = execute(None, &store).expect("clean command should succeed");
        assert!(matches!(outcome, CleanOutcome::RootMissing));
    }

    #[test]
    fn execute_removes_specific_context_file() {
        let store = InMemoryContextStore::default();
        let safe_path = resolve_validated_context_path("tk").unwrap();
        store.write_context_file(&safe_path, "content", false).unwrap();

        let outcome =
            execute(Some("tk".to_string()), &store).expect("targeted clean should succeed");
        match outcome {
            CleanOutcome::RemovedFile(path) => {
                assert!(path.to_string_lossy().contains(".tmp/tasks.md"));
            }
            other => panic!("expected RemovedFile, got {other:?}"),
        }
    }
}
