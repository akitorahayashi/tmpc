use crate::context_files::{ContextFileStore, ContextWriteOutcome, STORE_DIR};
use crate::error::{AppError, NotFoundError};
use crate::project_fs::SafePath;
use std::ffi::OsStr;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

const GITIGNORE_FILE: &str = ".gitignore";

#[derive(Debug, Clone)]
pub struct LocalContextFileStore {
    workspace_root: PathBuf,
}

impl LocalContextFileStore {
    pub fn new(workspace_root: PathBuf) -> Self {
        Self { workspace_root }
    }

    fn root(&self) -> PathBuf {
        self.workspace_root.join(STORE_DIR)
    }
}

impl ContextFileStore for LocalContextFileStore {
    fn context_file_exists(&self, relative_path: &SafePath) -> Result<bool, AppError> {
        Ok(self.root().join(relative_path).exists())
    }

    fn write_context_file(
        &self,
        relative_path: &SafePath,
        contents: &str,
        force: bool,
    ) -> Result<ContextWriteOutcome, AppError> {
        let root = self.root();
        // `relative_path` is a `SafePath`, so joining it under the store root cannot
        // escape the directory; the boundary is enforced by construction, not by a
        // runtime `starts_with` check.
        let target_path = root.join(relative_path);

        // Skip early when the file exists and no overwrite was requested: no
        // directory or `.gitignore` seeding, no write.
        if !force && target_path.exists() {
            return Ok(ContextWriteOutcome {
                path: target_path,
                existed: true,
                overwritten: false,
            });
        }

        if !root.exists() {
            fs::create_dir(&root)?;
        }
        let gitignore = root.join(GITIGNORE_FILE);
        if !gitignore.exists() {
            let mut file = OpenOptions::new().write(true).create_new(true).open(&gitignore)?;
            writeln!(file, "*")?;
        }
        if let Some(parent) = target_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        if force {
            let existed = target_path.exists();
            fs::write(&target_path, contents)?;
            Ok(ContextWriteOutcome { path: target_path, existed, overwritten: existed })
        } else {
            match OpenOptions::new().write(true).create_new(true).open(&target_path) {
                Ok(mut file) => {
                    file.write_all(contents.as_bytes())?;
                    Ok(ContextWriteOutcome {
                        path: target_path,
                        existed: false,
                        overwritten: false,
                    })
                }
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                    Ok(ContextWriteOutcome { path: target_path, existed: true, overwritten: false })
                }
                Err(err) => Err(err.into()),
            }
        }
    }

    fn read_context_contents(&self, relative_path: &SafePath) -> Result<String, AppError> {
        let full_path = self.root().join(relative_path);

        if !full_path.is_file() {
            if full_path.exists() {
                return Err(AppError::NotFound(NotFoundError::ContextFile(format!(
                    "Path is not a file: {}",
                    relative_path.display()
                ))));
            }

            return Err(AppError::NotFound(NotFoundError::ContextFile(format!(
                "Context file not found: {}",
                relative_path.display()
            ))));
        }

        fs::read_to_string(&full_path).map_err(|err| {
            AppError::Io(std::io::Error::new(
                err.kind(),
                format!("Failed to read {}: {}", relative_path.display(), err),
            ))
        })
    }

    fn remove_context_root(&self) -> Result<bool, AppError> {
        let root = self.root();
        if root.exists() {
            for entry in fs::read_dir(&root)? {
                let entry = entry?;
                if entry.file_name() == OsStr::new(GITIGNORE_FILE) {
                    continue;
                }

                let file_type = entry.file_type()?;
                let path = entry.path();
                if file_type.is_dir() {
                    fs::remove_dir_all(path)?;
                } else {
                    fs::remove_file(path)?;
                }
            }

            return Ok(true);
        }

        Ok(false)
    }

    fn remove_context_file(&self, relative_path: &SafePath) -> Result<PathBuf, AppError> {
        let root = self.root();
        let target_path = root.join(relative_path);

        if target_path.exists() {
            fs::remove_file(&target_path)?;

            if let Some(parent) = target_path.parent() {
                for candidate in parent.ancestors() {
                    if !candidate.starts_with(&root) || candidate == root {
                        break;
                    }
                    if fs::remove_dir(candidate).is_err() {
                        break;
                    }
                }
            }

            return Ok(target_path);
        }

        Err(AppError::NotFound(NotFoundError::ContextFile(format!(
            "Context file not found: {}",
            target_path.display()
        ))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use tempfile::tempdir;

    fn safe(path: &str) -> SafePath {
        SafePath::try_from_path(Path::new(path)).unwrap()
    }

    #[test]
    fn write_context_file_creates_new_file_and_seeds_gitignore() {
        let workspace = tempdir().unwrap();
        let store = LocalContextFileStore::new(workspace.path().to_path_buf());

        let outcome = store.write_context_file(&safe("tasks.md"), "body", false).unwrap();

        assert!(!outcome.existed);
        assert!(!outcome.overwritten);
        assert_eq!(fs::read_to_string(&outcome.path).unwrap(), "body");
        let gitignore = workspace.path().join(STORE_DIR).join(".gitignore");
        assert_eq!(fs::read_to_string(gitignore).unwrap(), "*\n");
    }

    #[test]
    fn write_context_file_skips_existing_without_force() {
        let workspace = tempdir().unwrap();
        let store = LocalContextFileStore::new(workspace.path().to_path_buf());
        store.write_context_file(&safe("tasks.md"), "original", false).unwrap();

        let outcome = store.write_context_file(&safe("tasks.md"), "updated", false).unwrap();

        assert!(outcome.existed);
        assert!(!outcome.overwritten);
        assert_eq!(fs::read_to_string(&outcome.path).unwrap(), "original");
    }

    #[test]
    fn write_context_file_overwrites_with_force() {
        let workspace = tempdir().unwrap();
        let store = LocalContextFileStore::new(workspace.path().to_path_buf());
        store.write_context_file(&safe("tasks.md"), "original", false).unwrap();

        let outcome = store.write_context_file(&safe("tasks.md"), "updated", true).unwrap();

        assert!(outcome.existed);
        assert!(outcome.overwritten);
        assert_eq!(fs::read_to_string(&outcome.path).unwrap(), "updated");
    }

    #[test]
    fn context_file_exists_reflects_writes() {
        let workspace = tempdir().unwrap();
        let store = LocalContextFileStore::new(workspace.path().to_path_buf());

        assert!(!store.context_file_exists(&safe("tasks.md")).unwrap());
        store.write_context_file(&safe("tasks.md"), "body", false).unwrap();
        assert!(store.context_file_exists(&safe("tasks.md")).unwrap());
    }

    #[test]
    fn remove_context_file_reports_missing_as_context_file_not_found() {
        let workspace = tempdir().unwrap();
        let store = LocalContextFileStore::new(workspace.path().to_path_buf());

        let result = store.remove_context_file(&safe("tasks.md"));

        assert!(matches!(
            result,
            Err(AppError::NotFound(NotFoundError::ContextFile(ref msg)))
                if msg.contains("Context file not found")
        ));
    }

    #[test]
    fn remove_context_root_preserves_gitignore() {
        let workspace = tempdir().unwrap();
        let store = LocalContextFileStore::new(workspace.path().to_path_buf());
        let store_root = workspace.path().join(STORE_DIR);
        fs::create_dir_all(&store_root).unwrap();
        fs::write(store_root.join(".gitignore"), "*").unwrap();
        fs::write(store_root.join("tasks.md"), "task").unwrap();
        let nested_dir = store_root.join("nested");
        fs::create_dir_all(&nested_dir).unwrap();
        fs::write(nested_dir.join("notes.md"), "note").unwrap();

        let removed = store.remove_context_root().unwrap();

        assert!(removed);
        assert!(store_root.exists());
        assert!(store_root.join(".gitignore").exists());
        assert!(!store_root.join("tasks.md").exists());
        assert!(!store_root.join("nested").exists());
    }
}
