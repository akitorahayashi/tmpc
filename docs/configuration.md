# Configuration

## Environment overrides

| Variable            | Purpose                                                                                 |
|---------------------|-----------------------------------------------------------------------------------------|
| `MX_COMMANDS_ROOT`  | Override the snippet commands directory (defaults to `~/.config/mx/commands`). |
| `MX_CLIPBOARD_FILE` | Use a file for clipboard operations (both read and write) instead of system clipboard.  |
| `MX_CLIPBOARD_CMD`  | Provide a custom clipboard command if the auto-detected one is unavailable.             |
| `MX_COPY_CMD`       | Custom copy command; must be set together with `MX_PASTE_CMD`. Overrides the auto-detected clipboard commands. |
| `MX_PASTE_CMD`      | Custom paste command; must be set together with `MX_COPY_CMD`.                          |

Command strings (`MX_CLIPBOARD_CMD`, `MX_COPY_CMD`, `MX_PASTE_CMD`) are split on whitespace; quoting for arguments that contain spaces is not supported.
