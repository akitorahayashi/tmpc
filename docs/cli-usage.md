# CLI usage

```bash
# List available snippets
tc list (alias: ls)

# Print absolute commands root or snippet file path (alias: tc wh)
tc which
tc which wc
tc wh
tc wh wc
code "$(tc which)"
code "$(tc which wc)"

# Show version
tc --version

# Copy a snippet into the clipboard (uses pbcopy/wl-copy/xclip automatically)
tc copy wc (alias: tc c wc)

# Create context files with clipboard content (alias: tc t)
tc touch tk   # Creates .tmp/tasks.md with clipboard content
tc t rq       # Creates .tmp/requirements.md with clipboard content
tc t pd-tk    # Creates .tmp/pending/tasks.md with clipboard content
tc t tk1      # Creates .tmp/tasks/tasks1.md (dynamic numbered alias)

# View context file contents (alias: tc ct)
tc cat tk     # Displays contents of .tmp/tasks.md
tc ct rq      # Displays contents of .tmp/requirements.md
tc ct pd-tk   # Displays contents of .tmp/pending/tasks.md
tc ct docs/spec  # Displays contents of .tmp/docs/spec.md

# Force overwrite existing files
tc t tk --force      # Overwrites .tmp/tasks.md with clipboard content
tc t tk -f           # Short form

# Clean context files
tc cl             # Clears .tmp/ contents and keeps .tmp/.gitignore (alias for clean)
tc cl tk          # Deletes only .tmp/tasks.md
tc cl tk1         # Deletes only .tmp/tasks/tasks1.md

# Dynamic path support
tc t myfile          # Creates .tmp/myfile.md (auto-appends .md)
tc t docs/spec       # Creates .tmp/docs/spec.md (auto-creates directories)
tc t config.yaml     # Creates .tmp/config.yaml (preserves extension)
```

## Context Management Keys (Aliases)

| Key  | Path                        |
|------|-----------------------------|
| df   | `.tmp/diff.md`              |
| wn   | `.tmp/warnings.md`          |
| is   | `.tmp/issue.md`             |
| er   | `.tmp/error.md`             |
| rp   | `.tmp/report.md`            |
| if   | `.tmp/info.md`              |
| aif  | `.tmp/additional_info.md`   |
| rq   | `.tmp/requirements.md`      |
| tko  | `.tmp/tasks_outline.md`     |
| tk   | `.tmp/tasks.md`             |
| atk  | `.tmp/additional_tasks.md`  |
| rv   | `.tmp/review.md`            |
| rf   | `.tmp/reference.md`         |
| pl   | `.tmp/plan.md`              |
| sg   | `.tmp/suggestion.md`        |
| sm   | `.tmp/summary.md`           |
| cg   | `.tmp/changes.md`           |

## Dynamic Path Resolution

- Pending prefix: `pd-` prefix places the file under `pending/`.
    - `tc t pd-tk` -> `.tmp/pending/tasks.md`
    - `tc t pd-feature/spec` -> `.tmp/pending/feature/spec.md`
- Numbered aliases: `tk` followed by a number (e.g., `tk1`, `tk2`) maps to `tasks/tasks{N}.md`.

When no alias matches, the input is treated as a relative path:

- Extension completion: If no extension is specified, `.md` is automatically appended
- Directory creation: Parent directories are created automatically (e.g., `sdd/rq` creates `.tmp/sdd/rq.md`)
- Security: Path traversal attempts (using `..`) are rejected to prevent creating files outside `.tmp/`

## Default Clipboard Paste Behavior

`tc touch` automatically pastes clipboard contents into newly created context files. This is the default behavior.

`tc touch` does not overwrite existing files by default. It displays a warning `⚠️ Context file already exists`.

To overwrite an existing file, use the `--force` (or `-f`) flag. This will overwrite the file with the current clipboard content.

Common workflow:
1. Copy error message or specification from browser
2. Run `tc t er` to save it as `.tmp/error.md`
3. View it with `tc ct er` or reference it in your work using template placeholders like `{{.tmp/error.md}}`

## Template placeholders (dynamic context)

- Write `{{relative/path.md}}` inside any snippet to inline the referenced file when the snippet is copied.
- Paths are always resolved relative to the current working directory (the directory you run `tc` from) and are validated with the same traversal checks as `tc t`.
- Missing files (or invalid paths) are replaced with a readable marker such as `[tc missing: .tmp/tasks.md (NotFound)]` so you can tell what went wrong.

Example:

```
Current status: {{.tmp/tasks.md}}
```

Combine this with the `tc t if`, `tc t rp`, or `tc t aif` aliases to keep context documents fresh and automatically inject their latest contents into prompts.
