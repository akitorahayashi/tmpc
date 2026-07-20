use crate::error::AppError;
use crate::snippets::{parse_frontmatter_metadata, SnippetCatalog, SnippetEntry};

#[derive(Debug, Clone)]
pub struct ListEntry {
    pub snippet: String,
    pub relative_path: String,
    pub metadata: Result<SnippetMetadata, ListEntryError>,
}

#[derive(Debug, Clone, Default)]
pub struct SnippetMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ListEntryError {
    Unreadable(String),
    InvalidFrontMatter(String),
}

pub fn execute(catalog: &dyn SnippetCatalog) -> Result<Vec<ListEntry>, AppError> {
    let snippets = catalog.enumerate_snippets()?;

    let mut entries: Vec<ListEntry> = snippets
        .into_iter()
        .map(|snippet| {
            let metadata = read_metadata(catalog, &snippet);
            ListEntry { snippet: snippet.key, relative_path: snippet.relative_path, metadata }
        })
        .collect();

    entries.sort_by(|a, b| a.snippet.cmp(&b.snippet));
    Ok(entries)
}

/// Reads and parses one snippet's metadata. A read or parse failure is captured
/// as a per-entry error so a single broken snippet never hides the rest of the
/// catalog; the caller surfaces it as a marker and a non-zero exit.
fn read_metadata(
    catalog: &dyn SnippetCatalog,
    snippet: &SnippetEntry,
) -> Result<SnippetMetadata, ListEntryError> {
    let content =
        catalog.read_snippet(snippet).map_err(|err| ListEntryError::Unreadable(err.to_string()))?;
    match parse_frontmatter_metadata(&content) {
        Ok(Some(fm)) => Ok(SnippetMetadata { title: fm.title, description: fm.description }),
        Ok(None) => Ok(SnippetMetadata::default()),
        Err(err) => Err(ListEntryError::InvalidFrontMatter(err.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snippets::InMemoryCatalog;
    use crate::snippets::SnippetEntry;

    fn snippet(key: &str, rel: &str, content: &str) -> (SnippetEntry, String) {
        (
            SnippetEntry {
                key: key.to_string(),
                relative_path: rel.to_string(),
                absolute_path: std::path::PathBuf::from(format!("commands/{rel}.md")),
            },
            content.to_string(),
        )
    }

    fn build_catalog(snippets: &[(SnippetEntry, String)]) -> InMemoryCatalog {
        let mut catalog = InMemoryCatalog::new(snippets.iter().map(|(e, _)| e.clone()).collect());
        for (entry, content) in snippets {
            catalog = catalog.with_content(entry, content);
        }
        catalog
    }

    fn metadata(entry: &ListEntry) -> &SnippetMetadata {
        match &entry.metadata {
            Ok(m) => m,
            Err(err) => panic!("expected metadata, got error: {err:?}"),
        }
    }

    #[test]
    fn execute_sorts_entries_by_snippet_name() {
        let catalog = build_catalog(&[snippet("wc", "w/wc", ""), snippet("aa", "a/aa", "")]);

        let entries = execute(&catalog).expect("list command should succeed");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].snippet, "aa");
        assert_eq!(entries[1].snippet, "wc");
    }

    #[test]
    fn execute_reads_title_and_description_from_frontmatter() {
        let catalog = build_catalog(&[snippet(
            "wc",
            "w/wc",
            "---\ntitle: Work on Tasks\ndescription: Critical planning\n---\nbody\n",
        )]);

        let entries = execute(&catalog).unwrap();
        assert_eq!(metadata(&entries[0]).title.as_deref(), Some("Work on Tasks"));
        assert_eq!(metadata(&entries[0]).description.as_deref(), Some("Critical planning"));
    }

    #[test]
    fn execute_returns_none_title_when_no_frontmatter() {
        let catalog = build_catalog(&[snippet("wc", "w/wc", "plain body\n")]);

        let entries = execute(&catalog).unwrap();
        assert!(metadata(&entries[0]).title.is_none());
        assert!(metadata(&entries[0]).description.is_none());
    }

    #[test]
    fn execute_handles_mix_of_frontmatter_and_plain_snippets() {
        let catalog = build_catalog(&[
            snippet("aa", "a/aa", "---\ntitle: AA\n---\nbody\n"),
            snippet("zz", "z/zz", "no frontmatter\n"),
        ]);

        let entries = execute(&catalog).unwrap();
        assert_eq!(entries[0].snippet, "aa");
        assert_eq!(metadata(&entries[0]).title.as_deref(), Some("AA"));
        assert_eq!(entries[1].snippet, "zz");
        assert!(metadata(&entries[1]).title.is_none());
    }

    #[test]
    fn execute_marks_unreadable_snippet_without_failing() {
        // Content is never registered, so read_snippet errors for this entry.
        let catalog = InMemoryCatalog::new(vec![SnippetEntry {
            key: "wc".to_string(),
            relative_path: "w/wc".to_string(),
            absolute_path: std::path::PathBuf::from("commands/w/wc.md"),
        }]);

        let entries = execute(&catalog).expect("list should succeed and mark the entry");
        assert!(matches!(entries[0].metadata, Err(ListEntryError::Unreadable(_))));
    }

    #[test]
    fn execute_marks_invalid_frontmatter_and_keeps_valid_entries() {
        let catalog = build_catalog(&[
            snippet("aa", "a/aa", "---\ntitle: Good\n---\nbody\n"),
            snippet("zz", "z/zz", "---\ntitle: [unclosed array\n---\nbody\n"),
        ]);

        let entries = execute(&catalog).expect("list should succeed with a mixed catalog");
        assert_eq!(metadata(&entries[0]).title.as_deref(), Some("Good"));
        assert!(matches!(entries[1].metadata, Err(ListEntryError::InvalidFrontMatter(_))));
    }
}
