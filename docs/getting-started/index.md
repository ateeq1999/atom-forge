# Getting Started with Atom Forge

Welcome to Atom Forge! This guide will help you create your first desktop application in under 10 minutes.

## Prerequisites

- Rust 1.76 or later
- `cargo` package manager

## Quick Start

### 1. Create a new project

```bash
cargo install forge-cli
forge new my-app
cd my-app
```

### 2. Project structure

```
my-app/
├── screens/           # Route screens (.atom files)
│   └── index.atom
├── components/        # Reusable components
├── src/
│   ├── main.rs       # Entry point
│   └── stores/       # State management
├── forge.toml        # Configuration
└── Cargo.toml
```

### 3. Run the app

```bash
forge dev
```

Your app should now be running at `http://localhost:3000`!

## Your first screen

Create `screens/index.atom`:

```atom
@vstack(class: "p-8 gap-4 items-center") {
  @text("Hello, Atom Forge!", class: "text-4xl font-bold")
  @button("Click me") {
    @on(press: handle_click())
  }
}
```

## Next Steps

- [Core Concepts](./core-concepts/) - Learn about stores, queries, and routing
- [Tutorial: Build a Notes App](./tutorials/notes-app/) - Step-by-step guide
- [Component Reference](./reference/components/) - All available UI components
