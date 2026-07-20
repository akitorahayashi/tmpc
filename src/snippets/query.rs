use crate::error::{AppError, ConfigError};
use crate::project_fs::SafePath;
use std::path::Path;

pub fn normalize_query(raw: &str) -> Result<SafePath, AppError> {
    let trimmed = raw.trim().trim_start_matches('/');
    if trimmed.is_empty() {
        return Err(AppError::ConfigError(ConfigError::EmptySnippetName));
    }

    let mut normalized = trimmed.replace('\\', "/");
    if let Some(stripped) = normalized.strip_prefix("commands/") {
        normalized = stripped.to_string();
    }
    if let Some(stripped) = normalized.strip_suffix(".md") {
        normalized = stripped.to_string();
    }

    // `SafePath` is the single traversal authority; propagate its error rather
    // than remapping it, so a bad snippet query and a bad context key report the
    // same `AppError::PathTraversal`.
    SafePath::try_from_path(Path::new(&normalized))
}

pub fn candidate_key(normalized_query: &str) -> String {
    // A normalized query has no empty segments, so `rsplit` always yields the
    // last path segment.
    normalized_query.rsplit('/').next().unwrap_or_default().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_query_rejects_empty_and_traversal() {
        assert!(normalize_query("  ").is_err());
        assert!(normalize_query("../secret").is_err());
        assert!(normalize_query("foo//bar").is_err());
    }

    #[test]
    fn normalize_query_strips_prefix_and_extension() {
        assert_eq!(normalize_query("commands/w/wc.md").unwrap().to_string(), "w/wc");
        assert_eq!(normalize_query("/foo").unwrap().to_string(), "foo");
    }
}
