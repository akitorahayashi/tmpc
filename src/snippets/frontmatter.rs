use serde::Deserialize;

/// Splits YAML front matter into `(yaml, body)`. Returns `None` when `content`
/// has no opening `---` fence or no closing fence, in which case there is no
/// front matter to separate.
fn split_frontmatter(content: &str) -> Option<(&str, &str)> {
    let open_len = if content.starts_with("---\r\n") {
        5
    } else if content.starts_with("---\n") {
        4
    } else {
        return None;
    };

    let after_open = &content[open_len..];
    let close_pos = find_closing_fence(after_open)?;
    let yaml = &after_open[..close_pos];

    let fence_and_after = &after_open[close_pos..];
    let fence_len = if fence_and_after.starts_with("---\r\n") {
        5
    } else if fence_and_after.starts_with("---\n") {
        4
    } else {
        3 // "---" at end of file without trailing newline
    };
    let body = &after_open[close_pos + fence_len..];

    Some((yaml, body))
}

/// Strips the YAML front matter from `content` and returns the body.
/// If no valid front matter exists, returns `content` unchanged.
pub fn strip_frontmatter(content: &str) -> &str {
    match split_frontmatter(content) {
        Some((_, body)) => body,
        None => content,
    }
}

/// Returns the YAML string inside front matter, or `None` if absent / malformed.
fn parse_frontmatter(content: &str) -> Option<&str> {
    split_frontmatter(content).map(|(yaml, _)| yaml)
}

fn find_closing_fence(text: &str) -> Option<usize> {
    let mut start = 0;
    loop {
        let end = text[start..].find('\n').map(|i| start + i).unwrap_or(text.len());
        let line = &text[start..end];
        if line.strip_suffix('\r').unwrap_or(line) == "---" {
            return Some(start);
        }
        if end == text.len() {
            break;
        }
        start = end + 1;
    }
    None
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SnippetFrontmatter {
    pub title: Option<String>,
    pub description: Option<String>,
}

pub fn parse_frontmatter_metadata(
    content: &str,
) -> Result<Option<SnippetFrontmatter>, serde_yaml::Error> {
    let Some(yaml) = parse_frontmatter(content) else {
        return Ok(None);
    };
    Ok(Some(serde_yaml::from_str(yaml)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_frontmatter_returning_body() {
        let content = "---\ntitle: Hello\n---\nbody content\n";
        assert_eq!(strip_frontmatter(content), "body content\n");
    }

    #[test]
    fn no_frontmatter_returns_input_unchanged() {
        let content = "just a body\n";
        assert_eq!(strip_frontmatter(content), "just a body\n");
    }

    #[test]
    fn unclosed_frontmatter_returns_input_unchanged() {
        let content = "---\ntitle: Hello\nbody without close";
        assert_eq!(strip_frontmatter(content), content);
    }

    #[test]
    fn empty_body_after_frontmatter() {
        let content = "---\ntitle: T\n---\n";
        assert_eq!(strip_frontmatter(content), "");
    }

    #[test]
    fn only_fence_markers() {
        let content = "---\n---\n";
        assert_eq!(strip_frontmatter(content), "");
    }

    #[test]
    fn parse_frontmatter_returns_yaml_string() {
        let content = "---\ntitle: My Title\ndescription: My desc\n---\nbody\n";
        let yaml = parse_frontmatter(content).unwrap();
        assert!(yaml.contains("title: My Title"));
    }

    #[test]
    fn parse_frontmatter_none_when_absent() {
        assert!(parse_frontmatter("no frontmatter").is_none());
    }

    #[test]
    fn parse_frontmatter_metadata_deserializes_fields() {
        let content = "---\ntitle: My Title\ndescription: My desc\n---\nbody\n";
        let fm = parse_frontmatter_metadata(content).unwrap().unwrap();
        assert_eq!(fm.title.as_deref(), Some("My Title"));
        assert_eq!(fm.description.as_deref(), Some("My desc"));
    }

    #[test]
    fn parse_frontmatter_metadata_handles_missing_fields() {
        let content = "---\ntitle: Only Title\n---\nbody\n";
        let fm = parse_frontmatter_metadata(content).unwrap().unwrap();
        assert_eq!(fm.title.as_deref(), Some("Only Title"));
        assert!(fm.description.is_none());
    }

    #[test]
    fn parse_frontmatter_metadata_none_when_no_frontmatter() {
        assert!(parse_frontmatter_metadata("no frontmatter").unwrap().is_none());
    }
}
