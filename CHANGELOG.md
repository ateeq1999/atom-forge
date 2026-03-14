# Changelog Policy

All notable changes to Atom Forge will be documented in this file.

## Format

We use [Conventional Commits](https://www.conventionalcommits.org/) for commit messages:

- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation
- `refactor:` Code refactoring
- `test:` Adding tests
- `chore:` Maintenance

## Release Process

1. Update version in `Cargo.toml`
2. Add entry to CHANGELOG.md under `[Unreleased]`
3. Create PR with changes
4. After merge, tag release: `git tag v1.0.0 && git push --tags`

## Unreleased

### Added
- Initial release of Atom Forge
- Core runtime with widget tree and signals
- File-based routing
- Pinia-style stores
- TanStack Query-style data fetching
- Drizzle-style ORM (forge-db)
- Animation system
- Form validation
- Plugin system
- i18n support
- Accessibility features
- Drag and drop
- Canvas drawing
- Offline support
- DevTools overlay
- Language Server (forge-ls)
- CLI with full command set

### Known Issues
- Performance targets not yet met (60fps benchmark pending)
- Binary size optimization in progress
