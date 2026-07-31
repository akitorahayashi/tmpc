use crate::clipboard::Clipboard;
use crate::error::AppError;
use crate::project_fs::{SafePath, WorkspaceFileReader};
use crate::snippets::{strip_frontmatter, SnippetCatalog};
use std::borrow::Cow;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct CopyOutcome {
    pub snippet: String,
    pub relative_path: String,
    pub absolute_path: std::path::PathBuf,
}

pub fn execute(
    snippet: &str,
    catalog: &dyn SnippetCatalog,
    clipboard: &dyn Clipboard,
    workspace_files: &dyn WorkspaceFileReader,
) -> Result<CopyOutcome, AppError> {
    let snippet_entry = catalog.resolve_snippet(snippet)?;
    let raw = catalog.read_snippet(&snippet_entry)?;
    let content = strip_frontmatter(&raw);
    let expanded = expand_placeholders(content, workspace_files);
    clipboard.copy(expanded.as_ref())?;

    Ok(CopyOutcome {
        snippet: snippet_entry.key,
        relative_path: snippet_entry.relative_path,
        absolute_path: snippet_entry.absolute_path,
    })
}

fn expand_placeholders<'a>(
    content: &'a str,
    workspace_files: &dyn WorkspaceFileReader,
) -> Cow<'a, str> {
    if !content.contains("{{") {
        return Cow::Borrowed(content);
    }

    let mut output = String::with_capacity(content.len());
    let mut parts = content.split("{{");

    if let Some(first) = parts.next() {
        output.push_str(first);
    } else {
        return Cow::Borrowed(content);
    }

    for part in parts {
        if let Some((token, rest)) = part.split_once("}}") {
            output.push_str(&render_placeholder(token, workspace_files));
            output.push_str(rest);
        } else {
            output.push_str("{{");
            output.push_str(part);
        }
    }

    Cow::Owned(output)
}

fn render_placeholder(raw_token: &str, workspace_files: &dyn WorkspaceFileReader) -> String {
    let trimmed = raw_token.trim();
    if trimmed.is_empty() {
        return format!("{{{{{raw_token}}}}}");
    }

    let safe_path = match SafePath::try_from_path(Path::new(trimmed)) {
        Ok(path) => path,
        Err(err) => return format!("[tc error: {}]", err),
    };

    match workspace_files.read_workspace_file(&safe_path) {
        Ok(contents) => contents,
        Err(err) => format!("[tc missing: {trimmed} ({})]", err.kind()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clipboard::InMemoryClipboard;
    use crate::project_fs::InMemoryWorkspaceFileReader;
    use crate::snippets::InMemoryCatalog;
    use crate::snippets::SnippetEntry;

    fn build_catalog_with_snippet(contents: &str) -> (InMemoryCatalog, std::path::PathBuf) {
        let snippet_path = std::path::PathBuf::from("commands/w/wc.md");
        let entry = SnippetEntry {
            key: "wc".to_string(),
            relative_path: "w/wc".to_string(),
            absolute_path: snippet_path.clone(),
        };
        let catalog = InMemoryCatalog::new(vec![entry.clone()]).with_content(&entry, contents);
        (catalog, snippet_path)
    }

    #[test]
    fn execute_copies_snippet_with_placeholder_expansion() {
        let (catalog, snippet_path) = build_catalog_with_snippet("header {{.tmp/info.md}}");
        let clipboard = InMemoryClipboard::default();
        let workspace_files = InMemoryWorkspaceFileReader::default();
        workspace_files.set_file(".tmp/info.md", "expanded");

        let outcome = execute("wc", &catalog, &clipboard, &workspace_files)
            .expect("copy command should succeed");

        assert_eq!(outcome.snippet, "wc");
        assert_eq!(outcome.relative_path, "w/wc");
        assert_eq!(outcome.absolute_path, snippet_path);
        assert_eq!(clipboard.contents(), "header expanded");
    }

    #[test]
    fn execute_surfaces_missing_snippet_errors() {
        let catalog = InMemoryCatalog::new(Vec::new());
        let clipboard = InMemoryClipboard::default();
        let workspace_files = InMemoryWorkspaceFileReader::default();

        let error = execute("unknown", &catalog, &clipboard, &workspace_files)
            .expect_err("missing snippet should fail");
        assert!(matches!(error, AppError::NotFound(crate::error::NotFoundError::Snippet(_))));
    }

    #[test]
    fn execute_marks_invalid_placeholder_as_error() {
        let (catalog, _) = build_catalog_with_snippet("{{../secret}}");
        let clipboard = InMemoryClipboard::default();
        let workspace_files = InMemoryWorkspaceFileReader::default();

        execute("wc", &catalog, &clipboard, &workspace_files)
            .expect("copy command should succeed with placeholder marker");
        assert!(clipboard.contents().contains("[tc error:"));
    }

    #[test]
    fn execute_keeps_unclosed_placeholder_literal() {
        let (catalog, _) = build_catalog_with_snippet("prefix {{.tmp/info.md");
        let clipboard = InMemoryClipboard::default();
        let workspace_files = InMemoryWorkspaceFileReader::default();
        workspace_files.set_file(".tmp/info.md", "expanded");

        execute("wc", &catalog, &clipboard, &workspace_files).expect("copy command should succeed");
        assert_eq!(clipboard.contents(), "prefix {{.tmp/info.md");
    }

    #[test]
    fn execute_strips_frontmatter_before_copy() {
        let (catalog, _) = build_catalog_with_snippet("---\ntitle: My Snippet\n---\nbody only\n");
        let clipboard = InMemoryClipboard::default();
        let workspace_files = InMemoryWorkspaceFileReader::default();

        execute("wc", &catalog, &clipboard, &workspace_files).expect("copy should succeed");
        assert_eq!(clipboard.contents(), "body only\n");
    }

    #[test]
    fn execute_strips_frontmatter_then_expands_placeholders() {
        let (catalog, _) =
            build_catalog_with_snippet("---\ntitle: T\n---\nheader {{.tmp/info.md}}");
        let clipboard = InMemoryClipboard::default();
        let workspace_files = InMemoryWorkspaceFileReader::default();
        workspace_files.set_file(".tmp/info.md", "injected");

        execute("wc", &catalog, &clipboard, &workspace_files).expect("copy should succeed");
        assert_eq!(clipboard.contents(), "header injected");
    }

    #[test]
    fn execute_unaffected_when_no_frontmatter() {
        let (catalog, _) = build_catalog_with_snippet("plain body\n");
        let clipboard = InMemoryClipboard::default();
        let workspace_files = InMemoryWorkspaceFileReader::default();

        execute("wc", &catalog, &clipboard, &workspace_files).expect("copy should succeed");
        assert_eq!(clipboard.contents(), "plain body\n");
    }
}
