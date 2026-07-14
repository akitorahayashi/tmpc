# Contributing

## Contribution Policies

### Coding Standards

- Formatter: `rustfmt` (configuration in `rustfmt.toml`).
- Linter: `clippy` with `-D warnings` (all warnings are errors; configuration in `clippy.toml`).

### Naming Conventions

- Structs and Enums: `PascalCase`
- Functions and Variables: `snake_case`
- Modules: `snake_case`, grouped by concept owner (`snippets/`, `context_files/`, `clipboard/`, `project_fs/`)

### Adding Tests

- Unit tests: defined in a `#[cfg(test)] mod tests` block beside the code they exercise.
- Test doubles: in-memory implementations exposed by their owner modules (`InMemoryCatalog`, `InMemoryContextStore`, `InMemoryClipboard`, `InMemoryWorkspaceFileReader`) stand in for the filesystem and clipboard adapters.
- CLI and integration tests: located under `tests/` (`tests/cli/`, `tests/context/`, `tests/snippets/`, `tests/security/`) and share the fixtures in `tests/harness/`.

### Configuration Files

| File                  | Purpose                           |
| --------------------- | --------------------------------- |
| `rust-toolchain.toml` | Pinned Rust toolchain version     |
| `Cargo.toml`          | Dependencies and package metadata |
| `rustfmt.toml`        | Formatter configuration           |
| `clippy.toml`         | Linter configuration              |

## Procedural Verification

### Verify Commands

All commands are run before submitting changes:

```bash
just fix
just check
just test
```
