# Contributing to rasm-tui

Thank you for your interest in contributing to rasm-tui!

## Development Setup

### Prerequisites

- Rust 1.70 or later
- AWS credentials (for manual testing against real AWS)

### Building

```bash
git clone https://github.com/mattjmcnaughton/rasm-tui.git
cd rasm-tui
cargo build
```

### Running Tests

```bash
cargo test
```

All tests use a `FakeSecretsRepository` and do not require AWS credentials.

### Running Locally

```bash
cargo run
```

This requires valid AWS credentials configured in your environment.

## Code Style

- Run `cargo fmt` before committing
- Run `cargo clippy` and address any warnings
- Follow existing code patterns and naming conventions

## Architecture

The codebase follows a layered architecture with clear separation of concerns:

```
main.rs       → Event loop, terminal I/O
app.rs        → Application state and business logic
tree.rs       → Tree data structure and navigation
secrets.rs    → Data layer with repository trait
ui/render.rs  → Rendering (takes immutable state, produces widgets)
```

Key design principles:
- **Dependency injection** - `App` is generic over `SecretsRepository`, enabling testing with `FakeSecretsRepository`
- **Separation of concerns** - UI rendering is independent of business logic
- **Testability** - Core logic can be tested without a terminal or AWS credentials

## Pull Request Process

1. Fork the repository and create a feature branch
2. Make your changes
3. Ensure all tests pass (`cargo test`)
4. Ensure no clippy warnings (`cargo clippy`)
5. Format your code (`cargo fmt`)
6. Submit a pull request with a clear description of your changes

## Adding New Features

When adding new features:

1. Add tests for new functionality
2. Update keybindings table in README.md if adding new key mappings
3. Consider the user experience - maintain vim-style conventions where possible

## Reporting Issues

When reporting issues, please include:

- Steps to reproduce
- Expected behavior
- Actual behavior
- Rust version (`rustc --version`)
- Operating system

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
