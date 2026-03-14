# Component Reference

## Layout

### `layout`

Page shell with header/sidebar/content slots.

```atom
@layout(class: "h-screen") {
  @fill(header) { My Header }
  @fill(sidebar) { My Sidebar }
  @fill(content) { My Content }
}
```

**Props**: `header`, `sidebar`, `content`, `class`

### `card`

Container with header, body, footer slots.

```atom
@card(class: "w-64") {
  @fill(header) { Title }
  @fill(body) { Content }
  @fill(footer) { Actions }
}
```

**Props**: `class`, `variant` (default, outlined, filled)

### `vstack` / `hstack`

Vertical/horizontal stack layout.

```atom
@vstack(class: "gap-4 items-center") { ... }
@hstack(class: "gap-2") { ... }
```

## Inputs

### `button`

```atom
@button("Click me", variant: "default", size: "md")
```

**Props**: `label`, `variant` (default, outline, ghost, destructive, link), `size` (sm, md, lg, icon), `disabled`

### `input`

```atom
@input(type: "text", label: "Name", placeholder: "Enter name")
```

**Props**: `type`, `label`, `placeholder`, `error`, `disabled`

### `select`

```atom
@select(options: [{label: "One", value: "1"}], label: "Choose")
```

## Feedback

### `alert`

```atom
@alert(variant: "info") {
  @fill(title) { Title }
  @fill(body) { Description }
}
```

**Props**: `variant` (info, success, warning, destructive)

### `spinner`

```atom
@spinner(size: "md")
```

### `toast`

```atom
@toast(title: "Saved!", variant: "success", duration: 3000)
```

## Data Display

### `data-table`

```atom
@data-table(columns: [...], data: [...], sortable: true)
```

### `avatar`

```atom
@avatar(src: "/img.png", fallback: "JD", size: "lg")
```

## Navigation

### `tabs`

```atom
@tabs(tabs: [{id: "1", label: "Tab 1"}])
```

### `sidebar`

```atom
@sidebar(items: [...], collapsible: true)
```
