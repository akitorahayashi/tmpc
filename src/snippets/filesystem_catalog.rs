use crate::error::{AppError, ConfigError};
use crate::project_fs::SafePath;
use crate::snippets::{SnippetCatalog, SnippetEntry};
use std::env;
use std::io;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct FilesystemSnippetCatalog {
    commands_root: PathBuf,
}

impl FilesystemSnippetCatalog {
    pub fn from_env() -> Result<Self, AppError> {
        if let Ok(custom) = env::var("MX_COMMANDS_ROOT") {
            return Ok(Self { commands_root: PathBuf::from(custom) });
        }

        let home = env::var("HOME")
            .map_err(|_| AppError::ConfigError(ConfigError::MissingEnvVar("HOME".to_string())))?;
        let root = PathBuf::from(home).join(".config").join("mx");
        Self::from_root(root)
    }

    pub fn from_root<P: AsRef<Path>>(root: P) -> Result<Self, AppError> {
        Ok(Self { commands_root: root.as_ref().join("commands") })
    }

    pub fn commands_root(&self) -> &Path {
        &self.commands_root
    }
}

impl SnippetCatalog for FilesystemSnippetCatalog {
    fn enumerate_snippets(&self) -> Result<Vec<SnippetEntry>, AppError> {
        if !self.commands_root.exists() {
            return Ok(Vec::new());
        }

        let mut files = Vec::new();
        for entry in WalkDir::new(&self.commands_root) {
            let entry = entry.map_err(|err| {
                let message = err.to_string();
                AppError::Io(err.into_io_error().unwrap_or_else(|| io::Error::other(message)))
            })?;
            if !entry.file_type().is_file() {
                continue;
            }
            if entry.path().extension().and_then(|ext| ext.to_str()) != Some("md") {
                continue;
            }

            let path = entry.path();
            let relative = path.strip_prefix(&self.commands_root).map_err(|_| {
                AppError::ConfigError(ConfigError::RelativePathDerivation(
                    path.display().to_string(),
                ))
            })?;
            let relative_without_ext = relative.with_extension("");
            let relative_path = SafePath::try_from_path(&relative_without_ext)?.to_string();
            let key = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .ok_or(AppError::ConfigError(ConfigError::InvalidUtf8))?
                .to_string();

            files.push(SnippetEntry { key, relative_path, absolute_path: entry.into_path() });
        }

        files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        Ok(files)
    }

    fn read_snippet(&self, entry: &SnippetEntry) -> Result<String, AppError> {
        std::fs::read_to_string(&entry.absolute_path).map_err(|err| {
            AppError::Io(std::io::Error::new(
                err.kind(),
                format!("Failed to read {}: {}", entry.absolute_path.display(), err),
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    struct EnvGuard {
        key: &'static str,
        original: Option<String>,
    }

    impl EnvGuard {
        fn set(key: &'static str, value: &Path) -> Self {
            let original = std::env::var(key).ok();
            std::env::set_var(key, value);
            Self { key, original }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            if let Some(value) = &self.original {
                std::env::set_var(self.key, value);
            } else {
                std::env::remove_var(self.key);
            }
        }
    }

    fn create_catalog(files: &[&str]) -> (FilesystemSnippetCatalog, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        let commands = dir.path().join("commands");
        fs::create_dir_all(&commands).unwrap();

        for file in files {
            let path = commands.join(file);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(path, "content").unwrap();
        }

        (FilesystemSnippetCatalog { commands_root: commands }, dir)
    }

    #[test]
    fn resolves_exact_and_key_queries() {
        let (catalog, _dir) = create_catalog(&["w/wc.md"]);
        assert_eq!(catalog.resolve_snippet("w/wc").unwrap().relative_path, "w/wc");
        assert_eq!(catalog.resolve_snippet("wc").unwrap().relative_path, "w/wc");
    }

    #[test]
    fn read_snippet_reads_file_contents() {
        let (catalog, _dir) = create_catalog(&["w/wc.md"]);
        let entry = catalog.resolve_snippet("wc").unwrap();
        assert_eq!(catalog.read_snippet(&entry).unwrap(), "content");
    }

    #[test]
    fn read_snippet_errors_with_path_for_missing_file() {
        let (catalog, _dir) = create_catalog(&[]);
        let entry = SnippetEntry {
            key: "missing".to_string(),
            relative_path: "missing".to_string(),
            absolute_path: catalog.commands_root().join("missing.md"),
        };
        let err = catalog.read_snippet(&entry).unwrap_err();
        assert!(err.to_string().contains("Failed to read"));
    }

    #[test]
    #[serial_test::serial]
    fn from_env_accepts_direct_commands_root() {
        let dir = tempdir().unwrap();
        let commands_dir = dir.path().join("commands_dir");
        fs::create_dir_all(commands_dir.join("w")).unwrap();
        fs::write(commands_dir.join("w/wc.md"), "content").unwrap();

        let _env_guard = EnvGuard::set("MX_COMMANDS_ROOT", &commands_dir);
        let result = FilesystemSnippetCatalog::from_env().unwrap().resolve_snippet("wc").unwrap();

        assert_eq!(result.relative_path, "w/wc");
    }
}
