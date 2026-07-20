mod cat;
mod clean;
mod copy;
mod list;
mod touch;
mod which;

pub use cat::execute as cat_context;
pub use clean::{execute as clean_context, CleanOutcome};
pub use copy::{execute as copy_snippet, CopyOutcome};
pub use list::{execute as list_snippets, ListEntry, ListEntryError, SnippetMetadata};
pub use touch::{execute as touch_context, TouchOutcome};
pub use which::{execute as which_path, WhichOutcome};
