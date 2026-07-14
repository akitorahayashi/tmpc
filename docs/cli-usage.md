# CLI usage

```bash
# List available snippets
mx list (alias: ls)

# Print absolute commands root or snippet file path (alias: mx wh)
mx which
mx which wc
mx wh
mx wh wc
code "$(mx which)"
code "$(mx which wc)"

# Show version
mx --version

# Copy a snippet into the clipboard (uses pbcopy/wl-copy/xclip/clip automatically)
mx copy wc (alias: mx c wc)

# Create context files with clipboard content (alias: mx t)
mx touch tk   # Creates .mx/tasks.md with clipboard content
mx t rq       # Creates .mx/requirements.md with clipboard content
mx t pd-tk    # Creates .mx/pending/tasks.md with clipboard content
mx t tk1      # Creates .mx/tasks/tasks1.md (dynamic numbered alias)

# View context file contents (alias: mx ct)
mx cat tk     # Displays contents of .mx/tasks.md
mx ct rq      # Displays contents of .mx/requirements.md
mx ct pd-tk   # Displays contents of .mx/pending/tasks.md
mx ct docs/spec  # Displays contents of .mx/docs/spec.md

# Force overwrite existing files
mx t tk --force      # Overwrites .mx/tasks.md with clipboard content
mx t tk -f           # Short form

# Clean context files
mx cl             # Clears .mx/ contents and keeps .mx/.gitignore (alias for clean)
mx cl tk          # Deletes only .mx/tasks.md
mx cl tk1         # Deletes only .mx/tasks/tasks1.md

# Dynamic path support
mx t myfile          # Creates .mx/myfile.md (auto-appends .md)
mx t docs/spec       # Creates .mx/docs/spec.md (auto-creates directories)
mx t config.yaml     # Creates .mx/config.yaml (preserves extension)
```

## Context Management Keys (Aliases)

| Key  | Path                        |
|------|-----------------------------|
| df   | `.mx/diff.md`              |
| wn   | `.mx/warnings.md`          |
| is   | `.mx/issue.md`             |
| er   | `.mx/error.md`             |
| rp   | `.mx/report.md`            |
| if   | `.mx/info.md`              |
| aif  | `.mx/additional_info.md`   |
| rq   | `.mx/requirements.md`      |
| tko  | `.mx/tasks_outline.md`     |
| tk   | `.mx/tasks.md`             |
| atk  | `.mx/additional_tasks.md`  |
| rv   | `.mx/review.md`            |
| rf   | `.mx/reference.md`         |
| pl   | `.mx/plan.md`              |
| sg   | `.mx/suggestion.md`        |
| sm   | `.mx/summary.md`           |
| cg   | `.mx/changes.md`           |

## Dynamic Path Resolution

- Pending prefix: `pd-` prefix places the file under `pending/`.
    - `mx t pd-tk` -> `.mx/pending/tasks.md`
    - `mx t pd-feature/spec` -> `.mx/pending/feature/spec.md`
- Numbered aliases: `tk` followed by a number (e.g., `tk1`, `tk2`) maps to `tasks/tasks{N}.md`.

When no alias matches, the input is treated as a relative path:

- Extension completion: If no extension is specified, `.md` is automatically appended
- Directory creation: Parent directories are created automatically (e.g., `sdd/rq` creates `.mx/sdd/rq.md`)
- Security: Path traversal attempts (using `..`) are rejected to prevent creating files outside `.mx/`

## Default Clipboard Paste Behavior

`mx touch` automatically pastes clipboard contents into newly created context files. This is the default behavior.

`mx touch` does not overwrite existing files by default. It displays a warning `⚠️ Context file already exists`.

To overwrite an existing file, use the `--force` (or `-f`) flag. This will overwrite the file with the current clipboard content.

Common workflow:
1. Copy error message or specification from browser
2. Run `mx t er` to save it as `.mx/error.md`
3. View it with `mx ct er` or reference it in your work using template placeholders like `{{.mx/error.md}}`

## Template placeholders (dynamic context)

- Write `{{relative/path.md}}` inside any snippet to inline the referenced file when the snippet is copied.
- Paths are always resolved relative to the current working directory (the directory you run `mx` from) and are validated with the same traversal checks as `mx t`.
- Missing files (or invalid paths) are replaced with a readable marker such as `[mx missing: .mx/tasks.md (NotFound)]` so you can tell what went wrong.

Example:

```
Current status: {{.mx/tasks.md}}
```

Combine this with the `mx t if`, `mx t rp`, or `mx t aif` aliases to keep context documents fresh and automatically inject their latest contents into prompts.
