use crate::error::AppError;
use crate::snippets::{SnippetCatalog, SnippetEntry};
use std::collections::HashMap;
use std::path::PathBuf;

pub struct InMemoryCatalog {
    entries: Vec<SnippetEntry>,
    contents: HashMap<PathBuf, String>,
}

impl InMemoryCatalog {
    pub fn new(entries: Vec<SnippetEntry>) -> Self {
        Self { entries, contents: HashMap::new() }
    }

    pub fn with_content(mut self, entry: &SnippetEntry, content: &str) -> Self {
        self.contents.insert(entry.absolute_path.clone(), content.to_string());
        self
    }
}

impl SnippetCatalog for InMemoryCatalog {
    fn enumerate_snippets(&self) -> Result<Vec<SnippetEntry>, AppError> {
        Ok(self.entries.clone())
    }

    fn read_snippet(&self, entry: &SnippetEntry) -> Result<String, AppError> {
        self.contents.get(&entry.absolute_path).cloned().ok_or_else(|| {
            AppError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("No in-memory content for {}", entry.absolute_path.display()),
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(key: &str, relative_path: &str) -> SnippetEntry {
        SnippetEntry {
            key: key.to_string(),
            relative_path: relative_path.to_string(),
            absolute_path: std::path::PathBuf::from(format!("/tmp/{relative_path}.md")),
        }
    }

    #[test]
    fn resolve_snippet_normalizes_query_and_matches_by_key() {
        let catalog = InMemoryCatalog::new(vec![entry("wc", "w/wc")]);

        // The default resolution normalizes `commands/…​.md` queries, matching the
        // filesystem catalog rather than the old raw-string lookup.
        assert_eq!(catalog.resolve_snippet("commands/w/wc.md").unwrap().relative_path, "w/wc");
        assert_eq!(catalog.resolve_snippet("w/wc").unwrap().relative_path, "w/wc");
        assert_eq!(catalog.resolve_snippet("wc").unwrap().relative_path, "w/wc");
    }

    #[test]
    fn resolve_snippet_reports_duplicate_keys() {
        let catalog = InMemoryCatalog::new(vec![entry("wc", "a/wc"), entry("wc", "b/wc")]);
        let error = catalog.resolve_snippet("wc").unwrap_err();
        assert!(matches!(
            error,
            AppError::ConfigError(crate::error::ConfigError::DuplicateSnippet(_))
        ));
    }

    #[test]
    fn resolve_snippet_reports_missing() {
        let catalog = InMemoryCatalog::new(Vec::new());
        let error = catalog.resolve_snippet("nope").unwrap_err();
        assert!(matches!(error, AppError::NotFound(crate::error::NotFoundError::Snippet(_))));
    }
}
