# Tutorial: Build a Notes App

In this tutorial, you'll build a complete notes application with create, read, update, delete functionality.

## Prerequisites

- Atom Forge installed
- Basic Rust knowledge

## Step 1: Setup

```bash
forge new notes-app
cd notes-app
```

## Step 2: Define the database schema

Create `src/db/schema.rs`:

```rust
table!(notes {
    id:         Uuid, primary_key, default: Uuid::new_v4(),
    title:      String, not_null,
    content:    String,
    created_at: Timestamp, not_null, default: now(),
    updated_at: Timestamp, not_null, default: now(),
});
```

## Step 3: Generate migrations

```bash
forge db:generate create_notes
```

## Step 4: Create the store

Create `src/stores/notes_store.rs`:

```rust
#[forge_store("notes")]
pub struct NotesStore {
    notes: Vec<Note>,
}

impl NotesStore {
    pub fn add_note(&mut self, title: String, content: String) {
        self.notes.push(Note { title, content, ..Default::default() });
    }
}
```

## Step 5: Create screens

Create `screens/index.atom`:

```atom
@store(notes)

@vstack(class: "p-4 gap-4") {
  @hstack(class: "justify-between") {
    @text("My Notes", class: "text-2xl font-bold")
    @button("Add Note") {
      @on(press: show_add_form = true)
    }
  }

  @each(note in notes.notes) {
    @card {
      @fill(header) { @text(note.title) }
      @fill(body) { @text(note.content) }
    }
  }
}
```

## Step 6: Run the app

```bash
forge dev
```

## Next Steps

- Add form validation with `#[forge_form]`
- Add search functionality with forge-db FTS
- Add real-time sync
