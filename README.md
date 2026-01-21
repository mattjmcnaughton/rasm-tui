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

### From source

```bash
git clone https://github.com/mattjmcnaughton/rasm-tui.git
cd rasm-tui
cargo build --release
```

The binary will be available at `./target/release/rasm-tui`.

### Using cargo install

```bash
cargo install --path .
```

This installs the binary to `~/.cargo/bin/rasm-tui`.

## Usage

```bash
rasm-tui
```

Or if running from the project directory without installing:

```bash
cargo run --release
```

### Basic Workflow

1. **Browse secrets** - Use `j`/`k` to navigate, `h`/`l` to collapse/expand directories
2. **View a secret** - Press `Enter` or `l` on a secret to view its details
3. **Toggle visibility** - Press `Space` to reveal/hide the secret value
4. **Edit a secret** - Press `e` or `i` to open in your `$EDITOR`
5. **Create a secret** - Press `o` to create a new secret
6. **Delete a secret** - Press `d` to delete (with confirmation)
7. **Copy to clipboard** - Press `y` to copy the secret value

### JSON Secrets

When viewing a secret that contains a JSON object, you can:
- Navigate between fields with `j`/`k`
- Copy individual field values with `y`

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
