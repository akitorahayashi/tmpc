use crate::error::{AppError, ConfigError};
use crate::snippets::{parse_frontmatter_metadata, SnippetCatalog};

#[derive(Debug, Clone)]
pub struct ListEntry {
    pub snippet: String,
    pub relative_path: String,
    pub title: Option<String>,
    pub description: Option<String>,
}

pub fn execute(catalog: &dyn SnippetCatalog) -> Result<Vec<ListEntry>, AppError> {
    let snippets = catalog.enumerate_snippets()?;

    let mut entries: Vec<ListEntry> = snippets
        .into_iter()
        .map(|snippet| {
            let content = catalog.read_snippet(&snippet)?;
            let (title, description) = match parse_frontmatter_metadata(&content) {
                Ok(Some(fm)) => (fm.title, fm.description),
                Ok(None) => (None, None),
                Err(e) => {
                    return Err(ConfigError::Other(format!(
                        "Failed to parse frontmatter in snippet: {}: {}",
                        snippet.absolute_path.display(),
                        e
                    ))
                    .into())
                }
            };

            Ok(ListEntry {
                snippet: snippet.key,
                relative_path: snippet.relative_path,
                title,
                description,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;

    entries.sort_by(|a, b| a.snippet.cmp(&b.snippet));
    Ok(entries)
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
        assert_eq!(entries[0].title.as_deref(), Some("Work on Tasks"));
        assert_eq!(entries[0].description.as_deref(), Some("Critical planning"));
    }

    #[test]
    fn execute_returns_none_title_when_no_frontmatter() {
        let catalog = build_catalog(&[snippet("wc", "w/wc", "plain body\n")]);

        let entries = execute(&catalog).unwrap();
        assert!(entries[0].title.is_none());
        assert!(entries[0].description.is_none());
    }

    #[test]
    fn execute_handles_mix_of_frontmatter_and_plain_snippets() {
        let catalog = build_catalog(&[
            snippet("aa", "a/aa", "---\ntitle: AA\n---\nbody\n"),
            snippet("zz", "z/zz", "no frontmatter\n"),
        ]);

        let entries = execute(&catalog).unwrap();
        assert_eq!(entries[0].snippet, "aa");
        assert_eq!(entries[0].title.as_deref(), Some("AA"));
        assert_eq!(entries[1].snippet, "zz");
        assert!(entries[1].title.is_none());
    }

    #[test]
    fn execute_fails_when_snippet_content_is_unavailable() {
        let catalog = InMemoryCatalog::new(vec![SnippetEntry {
            key: "wc".to_string(),
            relative_path: "w/wc".to_string(),
            absolute_path: std::path::PathBuf::from("commands/w/wc.md"),
        }]);
        let result = execute(&catalog);
        assert!(result.is_err());
    }

    #[test]
    fn execute_fails_on_invalid_frontmatter() {
        let catalog =
            build_catalog(&[snippet("wc", "w/wc", "---\ntitle: [unclosed array\n---\nbody\n")]);

        let result = execute(&catalog);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Failed to parse frontmatter in snippet"));
    }
}
