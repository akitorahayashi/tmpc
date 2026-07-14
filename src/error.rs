use std::io;

#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error(transparent)]
    Io(#[from] io::Error),

    #[error(transparent)]
    ConfigError(#[from] ConfigError),

    #[error(transparent)]
    NotFound(#[from] NotFoundError),

    #[error(transparent)]
    ClipboardError(#[from] ClipboardError),

    #[error(transparent)]
    PathTraversal(#[from] PathTraversalError),
}

#[derive(thiserror::Error, Debug)]
pub enum ConfigError {
    #[error("Missing environment variable: {0}")]
    MissingEnvVar(String),
    #[error("Duplicate snippet: {0}")]
    DuplicateSnippet(String),
    #[error("Empty snippet name")]
    EmptySnippetName,
    #[error("Invalid UTF-8 in snippet path")]
    InvalidUtf8,
    #[error("Unable to derive relative path for: {0}")]
    RelativePathDerivation(String),
    #[error("File system error: {0}")]
    Io(String),
    #[error("Configuration error: {0}")]
    Other(String),
}

#[derive(thiserror::Error, Debug)]
pub enum NotFoundError {
    #[error("Snippet not found: {0}")]
    Snippet(String),
    #[error("Context file not found: {0}")]
    ContextFile(String),
}

#[derive(thiserror::Error, Debug)]
pub enum ClipboardError {
    #[error("Command not found or empty: {0}")]
    CommandMissing(String),
    #[error("Unsupported platform: {0}")]
    UnsupportedPlatform(String),
    #[error("Command execution failed: {0}")]
    ExecutionFailed(String),
    #[error("Command exited with non-zero status ({0}). Stderr: {1}")]
    NonZeroExit(i32, String),
    #[error("Invalid UTF-8 in clipboard content: {0}")]
    InvalidUtf8(String),
    #[error("Clipboard Error: {0}")]
    Other(String),
}

#[derive(thiserror::Error, Debug)]
pub enum PathTraversalError {
    #[error("Path traversal detected: {0}")]
    Detected(String),
}
