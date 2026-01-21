# rasm-tui

A terminal user interface (TUI) for managing AWS Secrets Manager secrets.

## Features

- Hierarchical tree browser for secrets (organized by `/` path delimiter)
- Vim-style keybindings for navigation
- Full CRUD operations (Create, Read, Update, Delete)
- Secret values hidden by default for security
- Uses your default AWS credentials

## Requirements

- Rust 1.70+
- AWS credentials configured (via environment variables, AWS CLI, or IAM role)

## Installation

```bash
cargo build --release
```

## Usage

```bash
cargo run
```

Or after building:

```bash
./target/release/rasm-tui
```

## Keybindings

### Tree Browser

| Key | Action |
|-----|--------|
| `j` / `↓` | Move cursor down |
| `k` / `↑` | Move cursor up |
| `h` / `←` | Collapse node / go to parent |
| `l` / `→` / `Enter` | Expand node / view secret |
| `gg` | Go to top |
| `G` | Go to bottom |
| `o` | Create new secret |
| `d` | Delete secret |
| `r` | Refresh list |
| `/` | Search/filter |
| `q` | Quit |

### Secret View

| Key | Action |
|-----|--------|
| `Esc` / `q` | Return to browser |
| `Space` | Toggle value visibility |
| `e` / `i` | Edit secret |
| `y` | Copy value to clipboard |

### Input/Edit Mode

| Key | Action |
|-----|--------|
| `Esc` | Cancel |
| `Enter` | Save |

## AWS Configuration

The application uses the default AWS credential chain:

1. Environment variables (`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`)
2. AWS credentials file (`~/.aws/credentials`)
3. IAM instance profile (when running on EC2)

Set the region via `AWS_REGION` or `AWS_DEFAULT_REGION` environment variable.

## License

MIT
