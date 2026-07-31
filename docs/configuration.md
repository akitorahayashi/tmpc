# Configuration

## Environment overrides

| Variable              | Purpose                                                                                 |
|-----------------------|-------------------------------------------------------------------------------------------|
| `TMPC_COMMANDS_ROOT`  | Override the snippet commands directory (defaults to `~/.config/tmpc/commands`). |
| `TMPC_CLIPBOARD_FILE` | Use a file for clipboard operations (both read and write) instead of system clipboard.  |
| `TMPC_CLIPBOARD_CMD`  | Provide a custom clipboard command if the auto-detected one is unavailable.             |
| `TMPC_COPY_CMD`       | Custom copy command; must be set together with `TMPC_PASTE_CMD`. Overrides the auto-detected clipboard commands. |
| `TMPC_PASTE_CMD`      | Custom paste command; must be set together with `TMPC_COPY_CMD`.                          |

Command strings (`TMPC_CLIPBOARD_CMD`, `TMPC_COPY_CMD`, `TMPC_PASTE_CMD`) are split on whitespace; quoting for arguments that contain spaces is not supported.
