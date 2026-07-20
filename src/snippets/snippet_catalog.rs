use crate::error::{AppError, ConfigError, NotFoundError};
use crate::snippets::{candidate_key, normalize_query, SnippetEntry};

pub trait SnippetCatalog {
    fn enumerate_snippets(&self) -> Result<Vec<SnippetEntry>, AppError>;

    /// Reads the raw contents of a resolved snippet. Owners that back snippets
    /// with files perform the read here, so the app layer never touches the
    /// filesystem directly.
    fn read_snippet(&self, entry: &SnippetEntry) -> Result<String, AppError>;

    /// Resolves a raw query to a single snippet. The query is normalized (the
    /// `commands/` prefix and `.md` suffix are stripped and path safety is
    /// enforced), then matched first by exact relative path and otherwise by key.
    /// Ambiguous matches are a `DuplicateSnippet` error; no match is a
    /// `NotFound::Snippet` error. Provided here so every catalog resolves
    /// identically over its `enumerate_snippets`.
    fn resolve_snippet(&self, raw_query: &str) -> Result<SnippetEntry, AppError> {
        let normalized = normalize_query(raw_query)?;
        let normalized_str = normalized.to_string();
        let query_key = candidate_key(&normalized_str);

        let mut exact_matches = Vec::new();
        let mut key_matches = Vec::new();

        for snippet in self.enumerate_snippets()? {
            if snippet.relative_path == normalized_str {
                exact_matches.push(snippet);
            } else if snippet.key == normalized_str || snippet.key == query_key {
                key_matches.push(snippet);
            }
        }

        if exact_matches.len() == 1 {
            return Ok(exact_matches.remove(0));
        }

        if exact_matches.len() > 1 {
            return Err(AppError::ConfigError(ConfigError::DuplicateSnippet(format!(
                "Multiple snippets match '{raw_query}': {}",
                join_relative_paths(&exact_matches)
            ))));
        }

        if key_matches.is_empty() {
            return Err(AppError::NotFound(NotFoundError::Snippet(format!(
                "No snippet named '{raw_query}'"
            ))));
        }

        if key_matches.len() > 1 {
            return Err(AppError::ConfigError(ConfigError::DuplicateSnippet(format!(
                "Multiple snippets share the name '{raw_query}': {}",
                join_relative_paths(&key_matches)
            ))));
        }

        Ok(key_matches.remove(0))
    }
}

fn join_relative_paths(snippets: &[SnippetEntry]) -> String {
    snippets.iter().map(|snippet| snippet.relative_path.clone()).collect::<Vec<_>>().join(", ")
}
