# tmpc

`tp` is a Rust CLI that unifies two daily workflows:

1. Snippet copy: type `tp copy <snippet>` (alias `tp c`) to stream any markdown snippet under
   `~/.config/tmpc/commands/` into your clipboard.
2. Context orchestration: type `tp touch <key>` (alias `tp t`) to create context files in your project with clipboard content, and `tp cat <key>` (alias `tp ct`) to view their contents.

`tp` runs on macOS and Linux.

## Storage layout

```text
~/.config/tmpc/
  commands/
    w/wc.md
    sdd/sdd-0-rq.md
    ... (any nested directory structure)
```

- Snippet lookup scans `commands/` recursively for `.md` files. Both `tp c wc` and `tp c w/wc` resolve to
  `commands/w/wc.md`.
- `tp which` (alias: `tp wh`) prints the absolute commands root path. `tp which <snippet>` prints the absolute path for the resolved snippet file.

## Architecture

The crate is organized by explicit ownership boundaries:

- `src/cli/`: clap parsing, terminal output, and process-facing behavior.
- `src/app/`: use-case orchestration modules at the app root (`list`, `copy`, `which`, `touch`, `cat`, `clean`).
- `src/snippets/`: snippet models, lookup contracts, and filesystem catalog implementation.
- `src/context_files/`: context alias/path resolution and context lifecycle storage.
- `src/clipboard/`: clipboard contract and system/file implementations.
- `src/project_fs/`: safe path validation and project-root filesystem concerns.
- `src/error.rs`: shared application error boundary.

## Documentation

- [CLI usage](docs/cli-usage.md): Learn how to use the CLI, manage context aliases, and work with dynamic paths.
- [Configuration](docs/configuration.md): Environment variables and other ways to configure `tp`.
- [Development guide](docs/development-guide.md): Instructions for setting up the development environment, running tests, and contributing.
