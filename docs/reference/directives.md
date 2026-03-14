# Directive Reference

## Control Flow

### `@if`

```atom
@if(condition) { 
  @text("Yes!") 
} @else { 
  @text("No!") 
}
```

**Signature**: `@if(condition) { body } @else { body }`

### `@each`

```atom
@each(item in items) {
  @text(item.name)
} @empty {
  @text("No items")
}
```

**Signature**: `@each(item in collection) { body } @empty { empty_body }`

### `@let`

```atom
@let(greeting = "Hello, " + name)
@greeting
```

**Signature**: `@let(name = expression)`

## Components

### `@use`

```atom
@!use('components/button', { label: "Click me" })

@use('components/card') {
  @fill(header) { Card Title }
}
```

**Signature**: `@!use('path', { props })` or `@use('path', { props }) { @fill(name) { ... } }`

### `@slot` / `@fill`

```atom
@slot(name: "header")
@fill(name) { Content for slot }
```

## State

### `@store`

```atom
@store(users)
{{ users.name }}
```

**Signature**: `@store(name)`

### `@query`

```atom
@query(get_user, { id: 1 }, as: user)
@user.data.name
```

**Signature**: `@query(fn_name, { args }, as: alias)`

### `@mutation`

```atom
@mutation(create_user, invalidates: ["get_users"], as: create)
@create.mutate({ name: "Alice" })
```

**Signature**: `@mutation(fn_name, invalidates: [...], as: alias)`

## Lifecycle

### `@on_mount`

```atom
@on_mount({
  console.log("Component mounted!");
})
```

### `@on_unmount`

```atom
@on_unmount({
  cleanup();
})
```

### `@on_update`

```atom
@on_update(count, {
  console.log("Count changed:", count);
})
```

## Navigation

### `@navigate`

```atom
@navigate("/users/1")
@navigate.back()
@navigate.replace("/login")
```

## Error Handling

### `@catch`

```atom
@catch(as: error) {
  @fill(fallback) {
    @text(error.message)
  }
}
```
