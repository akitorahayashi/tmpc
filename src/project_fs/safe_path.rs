use crate::error::{AppError, PathTraversalError};
use std::path::{Component, Path, PathBuf};

/// A strongly typed wrapper around a path that has been validated
/// to contain only safe, relative components, preventing path traversal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SafePath {
    inner: PathBuf,
}

impl SafePath {
    /// Attempts to create a SafePath from a given Path.
    /// Fails if the path contains empty, absolute, or traversal segments.
    pub fn try_from_path(path: &Path) -> Result<Self, AppError> {
        let path_str = path.to_str().ok_or_else(|| {
            AppError::PathTraversal(PathTraversalError::Detected("Invalid UTF-8 path".to_string()))
        })?;

        // Strictly reject any segments that are '.', '..', or empty (e.g., //)
        // This ensures the path is clean and avoids any traversal attempts or redundant segments.
        for segment in path_str.split(['/', '\\']) {
            if segment == "." || segment == ".." || segment.is_empty() {
                return Err(AppError::PathTraversal(PathTraversalError::Detected(format!(
                    "Invalid path. Path contains unsafe or redundant segments: '{path_str}'"
                ))));
            }
        }

        let mut inner = PathBuf::new();
        for component in path.components() {
            match component {
                Component::Normal(segment) => inner.push(segment),
                Component::CurDir => {
                    return Err(AppError::PathTraversal(PathTraversalError::Detected(
                        "Path contains unsafe segments ('.')".to_string(),
                    )));
                }
                _ => {
                    return Err(AppError::PathTraversal(PathTraversalError::Detected(
                        "Invalid path. Cannot create or access files outside of the allowed directory."
                            .to_string(),
                    )));
                }
            }
        }

        Ok(Self { inner })
    }
}

impl AsRef<Path> for SafePath {
    fn as_ref(&self) -> &Path {
        &self.inner
    }
}

impl AsRef<std::ffi::OsStr> for SafePath {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.inner.as_os_str()
    }
}

impl std::ops::Deref for SafePath {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl std::fmt::Display for SafePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // `SafePath` only ever holds `Normal` components, so joining them with `/`
        // yields a stable, platform-independent rendering.
        let joined = self
            .inner
            .components()
            .map(|component| component.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        write!(f, "{joined}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safepath_blocks_parent_and_absolute_paths() {
        assert!(SafePath::try_from_path(Path::new("../hack")).is_err());
        assert!(SafePath::try_from_path(Path::new("/abs")).is_err());
    }

    #[test]
    fn safepath_accepts_nested_relative_path() {
        assert!(SafePath::try_from_path(Path::new("docs/spec")).is_ok());
        assert!(SafePath::try_from_path(Path::new("notes..v2")).is_ok());
    }
}
