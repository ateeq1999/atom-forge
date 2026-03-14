# Contributing to Atom Forge

Thank you for your interest in contributing to Atom Forge!

## Development Process

1. Fork the repository
2. Create a feature branch from `develop`
3. Make your changes
4. Submit a pull request to `develop`

## Getting Started

```bash
# Clone your fork
git clone https://github.com/YOUR_USERNAME/atom-forge.git
cd atom-forge

# Add upstream
git remote add upstream https://github.com/ateeq1999/atom-forge.git

# Create a feature branch
git checkout -b feature/my-feature

# Build the project
cargo build

# Run tests
cargo test
```

## Coding Standards

- Run `cargo fmt` before committing
- Run `cargo clippy` and address all warnings
- Write tests for new functionality
- Update documentation for any API changes

## Commit Messages

Follow conventional commits:

- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation
- `refactor:` Code refactoring
- `test:` Adding tests
- `chore:` Maintenance

## Pull Request Process

1. Update documentation if needed
2. Add tests for new functionality
3. Ensure all CI checks pass
4. Update CHANGELOG.md if appropriate
5. Wait for review

## Code of Conduct

Please read our [Code of Conduct](CODE_OF_CONDUCT.md) before participating.
