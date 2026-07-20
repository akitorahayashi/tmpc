use crate::app;
use crate::app::{ListEntry, ListEntryError, SnippetMetadata};
use crate::error::{AppError, ConfigError};
use crate::snippets::FilesystemSnippetCatalog;

pub(crate) fn run() -> Result<(), AppError> {
    let storage = FilesystemSnippetCatalog::from_env()?;
    let entries = app::list_snippets(&storage)?;
    if entries.is_empty() {
        println!("(no snippets found)");
        return Ok(());
    }

    println!("📚 Available snippets:\n");
    let mut broken = 0usize;
    for ListEntry { snippet, relative_path, metadata } in entries {
        match metadata {
            Ok(SnippetMetadata { title, description }) => {
                println!("- {snippet} ({relative_path})");
                if let Some(title) = title {
                    println!("  • {title}");
                }
                if let Some(description) = description {
                    println!("    {description}");
                }
            }
            Err(err) => {
                broken += 1;
                let marker = match err {
                    ListEntryError::InvalidFrontMatter(e) => format!("invalid front matter: {e}"),
                    ListEntryError::Unreadable(e) => format!("unreadable: {e}"),
                };
                println!("- {snippet} ({relative_path}) [{marker}]");
            }
        }
    }

    if broken > 0 {
        return Err(AppError::ConfigError(ConfigError::Other(format!(
            "{broken} snippet(s) could not be listed; see the markers above"
        ))));
    }

    Ok(())
}
