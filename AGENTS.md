# tmpc

## Project Overview

`tc` is a Rust CLI for two workflows: resolving Markdown snippets from a recursive catalog and copying them to the clipboard, and managing clipboard-backed context files under `.tmp/`. The default snippet catalog is `~/.config/tmpc/commands/`; context files and snippet placeholders resolve from the process's current working directory. There is no upward project-root discovery.

The crate uses explicit ownership boundaries. `src/cli/` owns clap parsing, concrete adapter construction, terminal output, and process exit behavior. `src/app/` owns use-case orchestration over injected contracts. Concept owners (`src/snippets/`, `src/context_files/`, `src/clipboard/`, and `src/project_fs/`) own their contracts, models, and implementations. `src/error.rs` is the shared error boundary.

## Directory Structure

```text
src/
  main.rs            Binary entry point
  lib.rs             Public crate surface and use-case re-exports
  error.rs           AppError and domain error taxonomy
  env_lock.rs        Test-only environment-variable RAII guard
  cli/               Clap command definitions and process-facing adapters
  app/               One orchestration module per CLI use case
  snippets/          Catalog contract, lookup, front matter, and filesystem catalog
  context_files/     Context-key resolution and `.tmp/` lifecycle storage
  clipboard/         Clipboard contract and file/system implementations
  project_fs/        Current-directory workspace, SafePath, and workspace file reads
tests/
  cli/               End-to-end command, alias, output, and exit-status behavior
  context/           Context path and lifecycle contracts
  snippets/          Catalog lookup and placeholder expansion
  security/          Public path-traversal behavior
  harness/           TempDir, file-clipboard, and snippet-catalog fixtures
docs/
  cli-usage.md       Complete command and context-key reference
  configuration.md   Environment configuration
  development-guide.md
                     Development and testing conventions
```

## Testing

Unit tests are colocated in `#[cfg(test)]` modules under `src/`; they exercise owner logic through in-memory implementations compiled only for unit-test builds. Integration tests under `tests/` exercise the built CLI or the intentionally public path-resolution API with temporary directories, real filesystem adapters, and `TMPC_CLIPBOARD_FILE`.

Process-global environment mutations use `EnvVarGuard` and `#[serial]`. `tests/harness/` owns shared integration fixtures. The executable task surface is in `justfile`: `just fix` runs formatters, `just check` verifies formatting and Clippy with warnings denied, `just test` runs all targets and features, and `just coverage` enforces the coverage threshold.

## Core Concepts

### Snippet Catalog and Resolution

`FilesystemSnippetCatalog` recursively enumerates `.md` files below `TMPC_COMMANDS_ROOT` or the default commands directory. A `SnippetEntry` has a basename key, an extension-free relative path, and its backing catalog path. `SnippetCatalog::resolve_snippet()` normalizes supported query forms, prefers an exact relative-path match, then accepts a unique basename match; ambiguity and absence are explicit errors.

`copy` reads through the catalog contract, strips a complete `---`-fenced front matter block, expands `{{relative/path}}` placeholders from the current working directory, and writes the result through `Clipboard`. Invalid or unreadable placeholders become visible markers in the copied text. `list` treats `title` and `description` front matter as optional, emits every catalog entry, and returns a failure if any entry has unreadable or invalid metadata.

### Context Files

`resolve_validated_context_path()` is the shared key-resolution boundary for `touch`, `cat`, and targeted `clean`. `alias_registry.rs` owns fixed aliases; `pd-` adds the `pending/` prefix, `tkN` maps to `tasks/tasksN.md`, and unmatched keys are relative paths with `.md` added when they have no extension.

`LocalContextFileStore` joins resolved paths under `.tmp/` in the current working directory. `touch` reads the clipboard only when a write will occur, preserves an existing file unless `--force` is present, creates parent directories, and seeds `.tmp/.gitignore` with `*` on the first write. Root `clean` removes `.tmp/` contents while preserving `.gitignore`; targeted `clean` removes one resolved file and empty parent directories.

### Path Safety

`SafePath` is the lexical path-validation type shared by snippet queries, context keys, and placeholders. It accepts only non-empty relative `Normal` components and rejects absolute paths, `.`/`..`, repeated separators, and invalid UTF-8. It does not canonicalize paths or establish filesystem-level containment through symlinks; it represents validated path syntax, not a symlink-containment guarantee.

### Clipboard Selection

`clipboard_from_env()` selects `TMPC_CLIPBOARD_FILE` first. Otherwise, `SystemClipboard` accepts the paired `TMPC_COPY_CMD` and `TMPC_PASTE_CMD`, then the shared `TMPC_CLIPBOARD_CMD`, and finally platform defaults (`pbcopy`/`pbpaste` on macOS or detected `wl-copy`/`wl-paste` or `xclip` on Linux). Command overrides are whitespace-split program-and-argument lists, not shell command lines.

### CLI and Error Boundary

`src/cli/mod.rs` is the command and alias registry. CLI modules construct filesystem and clipboard adapters, invoke `src/app/`, and render outcomes. Every `AppError` is printed to stderr as `Error: ...` and exits with status 1; the no-subcommand path prints help successfully.

### Key Contracts

- `SnippetCatalog` owns enumeration, reads, and deterministic resolution.
- `ContextFileStore` owns context existence, writes, reads, and removal.
- `Clipboard` owns copy and paste operations.
- `WorkspaceFileReader` owns placeholder file reads relative to a workspace root.
- `SafePath` carries lexically validated relative paths across owner boundaries.

## Documentation Responsibilities

- `AGENTS.md` is the source map, cross-cutting invariants, and documentation index.
- `README.md` is the project overview, storage model, architecture summary, and documentation entry point.
- `docs/cli-usage.md` is the complete command, alias, context-key, and placeholder reference.
- `docs/configuration.md` is the environment-variable and clipboard-command reference.
- `docs/development-guide.md` is the local development and test-layer guide.
- `CONTRIBUTING.md` is the coding standard and procedural verification guide.
- `justfile` is the authoritative executable development task surface.
