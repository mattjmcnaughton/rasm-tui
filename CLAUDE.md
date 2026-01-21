# CLAUDE.md

This file provides context for Claude Code (or other AI assistants) when working with this codebase.

## Project Overview

rasm-tui is a terminal user interface for managing AWS Secrets Manager secrets. It provides a hierarchical tree browser with Vim-style keybindings.

## Architecture

```
src/
├── main.rs        # Entry point, terminal setup, async event loop
├── app.rs         # Application state machine and action handlers
├── secrets.rs     # Repository trait + AWS/fake implementations
├── tree.rs        # Tree data structure and navigation logic
├── editor.rs      # External editor integration
├── clipboard.rs   # System clipboard support
└── ui/
    ├── mod.rs     # Module exports
    └── render.rs  # All rendering logic using ratatui
```

### Key Design Patterns

- **Repository pattern**: `SecretsRepository` trait in `secrets.rs` with `AwsSecretsRepository` (real) and `FakeSecretsRepository` (testing)
- **Dependency injection**: `App<R: SecretsRepository>` is generic over the repository
- **State machine**: `Mode` enum in `app.rs` controls UI state (Browse, View, Create, DeleteConfirm)
- **Separation of concerns**: UI rendering in `ui/render.rs` takes immutable `&App` and produces widgets

## Common Tasks

### Running tests

```bash
cargo test
```

Tests use `FakeSecretsRepository` and don't require AWS credentials.

### Building

```bash
cargo build --release
```

### Checking code quality

```bash
cargo clippy
cargo fmt --check
```

## Key Files

- `app.rs` - Most business logic lives here. The `App` struct holds all state, and methods like `handle_*` process user actions.
- `secrets.rs` - Data layer. Modify this to change how secrets are fetched/stored.
- `tree.rs` - Tree construction and navigation. Secrets are organized by `/` delimiter in their names.
- `ui/render.rs` - All TUI rendering. Uses ratatui widgets.

## Testing Approach

- Unit tests are co-located with source code (in `#[cfg(test)]` modules)
- Tests use `FakeSecretsRepository` for fast, deterministic testing
- No integration tests against real AWS (yet)

## Dependencies

- `ratatui` - TUI framework
- `crossterm` - Terminal manipulation
- `aws-sdk-secretsmanager` - AWS API
- `tokio` - Async runtime
- `serde_json` - JSON handling

## Gotchas

- The app uses async/await with tokio, but the TUI event loop is synchronous with `poll` timeouts
- External editor support temporarily exits raw mode, runs the editor, then re-enters raw mode
- JSON secrets get special handling: field navigation and pretty-printing in the editor
