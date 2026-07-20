use crate::context_files::alias_registry::resolve_alias;
use crate::error::AppError;
use crate::project_fs::SafePath;
use std::path::{Path, PathBuf};

fn resolve_context_path(key: &str) -> PathBuf {
    let mut current_key = key;
    let mut prefix_path = PathBuf::new();

    if let Some(remainder) = current_key.strip_prefix("pd-") {
        prefix_path.push("pending");
        current_key = remainder;
    }

    if let Some(mapped) = resolve_alias(current_key) {
        return prefix_path.join(mapped);
    }

    if let Some(remainder) = current_key.strip_prefix("tk") {
        if !remainder.is_empty() && remainder.chars().all(char::is_numeric) {
            return prefix_path.join(format!("tasks/tasks{}.md", remainder));
        }
    }

    let mut path = prefix_path.join(current_key);
    if path.extension().is_none() {
        let file_name = path.file_name().and_then(|segment| segment.to_str()).unwrap_or("");
        if !file_name.starts_with('.') {
            path.set_extension("md");
        }
    }

    path
}

pub fn resolve_validated_context_path(key: &str) -> Result<SafePath, AppError> {
    let resolved = resolve_context_path(key);
    // The resolved-path check on the last line is the security boundary.
    // Resolution only prepends `pending/`/`tasks/` segments or appends an
    // extension, so it can never remove a traversal segment; validating the raw
    // key first is deliberate defense-in-depth against future changes to the
    // resolution logic, not a redundant check to be deleted.
    SafePath::try_from_path(Path::new(key))?;
    SafePath::try_from_path(&resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The happy-path resolution and traversal-rejection contract is owned by
    // tests/context/path_resolution.rs; these unit tests cover only the edge
    // cases that the public-API test does not express.

    #[test]
    fn numbered_task_alias_maps_to_tasks_subdir() {
        assert_eq!(resolve_context_path("tk12"), PathBuf::from("tasks/tasks12.md"));
    }

    #[test]
    fn pending_prefix_is_stripped_once() {
        // The `pd-` strip is single-pass: a repeated prefix stays in the filename
        // rather than nesting another `pending/` directory.
        assert_eq!(resolve_context_path("pd-pd-tk"), PathBuf::from("pending/pd-tk.md"));
    }

    #[test]
    fn validated_resolver_accepts_safe_repeated_dots() {
        assert!(resolve_validated_context_path("notes..v2").is_ok());
    }
}
