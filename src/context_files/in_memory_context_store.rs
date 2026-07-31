use crate::context_files::{ContextFileStore, ContextWriteOutcome, STORE_DIR};
use crate::error::AppError;
use crate::project_fs::SafePath;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Default)]
pub struct InMemoryContextStore {
    files: RefCell<HashMap<PathBuf, String>>,
}

impl ContextFileStore for InMemoryContextStore {
    fn context_file_exists(&self, relative_path: &SafePath) -> Result<bool, AppError> {
        let path = PathBuf::from(STORE_DIR).join(relative_path);
        Ok(self.files.borrow().contains_key(&path))
    }

    fn write_context_file(
        &self,
        relative_path: &SafePath,
        contents: &str,
        force: bool,
    ) -> Result<ContextWriteOutcome, AppError> {
        let path = PathBuf::from(STORE_DIR).join(relative_path);
        let existed = self.files.borrow().contains_key(&path);

        if existed && !force {
            return Ok(ContextWriteOutcome { path, existed: true, overwritten: false });
        }

        self.files.borrow_mut().insert(path.clone(), contents.to_string());
        Ok(ContextWriteOutcome { path, existed, overwritten: existed })
    }

    fn read_context_contents(&self, relative_path: &SafePath) -> Result<String, AppError> {
        let path = PathBuf::from(STORE_DIR).join(relative_path);
        self.files.borrow().get(&path).cloned().ok_or_else(|| {
            AppError::NotFound(crate::error::NotFoundError::ContextFile(format!(
                "Context file not found: {}",
                relative_path.display()
            )))
        })
    }

    fn remove_context_root(&self) -> Result<bool, AppError> {
        let had_entries = !self.files.borrow().is_empty();
        self.files.borrow_mut().clear();
        Ok(had_entries)
    }

    fn remove_context_file(&self, relative_path: &SafePath) -> Result<PathBuf, AppError> {
        let path = PathBuf::from(STORE_DIR).join(relative_path);
        if self.files.borrow_mut().remove(&path).is_some() {
            return Ok(path);
        }

        Err(AppError::NotFound(crate::error::NotFoundError::ContextFile(format!(
            "Context file not found: {}",
            path.display()
        ))))
    }
}
