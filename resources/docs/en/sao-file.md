---
title: The .sao File
description: Anatomy of a .sao file: declarations, template markup, layouts, blocks and optional TypeScript setup.
---

# The .sao File

A `.sao` file is a single-file view compiled once for server rendering, browser hydration and native UI targets. Every file follows a predictable top-to-bottom structure.

## Anatomy of a `.sao` view

```sao
@use saolaui::{ Theme, Button }
@use __component__ + 'todo-item' as TodoItem

@prop initialItems: Todo[] = []

@state items: Todo[] = initialItems
@state draft: string = ''
@computed remaining: number = items.filter((t) => !t.done).length

@await

<script setup lang="ts">
function add(): void {
    const title = draft.trim()
    if (!title) return
    setItems([...items, { id: Date.now(), title, done: false }])
    setDraft('')
}
</script>

<template>
    @extends(__layout__ + 'site', { title: 'Todos' })
    @block('content')
        <section class="todos">
            <form @submit.prevent(add())>
                <input @bind(draft) placeholder="New task">
                <Button variant="filled" label="Add" />
            </form>
            <p>{{ remaining }} left</p>
            <ul>
                <TodoItem #foreach="items as item" #key="item.id" :item="item" />
            </ul>
        </section>
    @endblock
</template>
```

## Rules of structure

1. **Declarations sit at the top**, outside `<script>` and `<template>`: `@use`, `@import`, `@props`, `@state`, `@computed`, `@const`, `@let`, `@asset`, then `@await`, `@useAuth`.
2. **`<script setup>` contains functions and lifecycle hooks only** (no `import` statements and no variable declarations). If your view needs no custom functions, omit `<script setup>` entirely.
3. **`<template>` contains the markup** rendered across all targets.
4. **Never write `@viewtype`**: the compiler infers whether a file is a layout (extended via `@extends`), a page (returned by a route handler), or a component (imported via `@use`).

## Layouts, blocks and SEO sections

Pages inherit a layout with `@extends` and fill named blocks:

- `@extends(__layout__ + 'site', { seo: seo, tab: 'home' })`
- `@block('content') ... @endblock` (consumed in the layout with `@useBlock('content')`)
- `@section('meta:title', 'Page Title')`, `@section('meta:description', '...')`, `@section('meta:canonical', seo.canonical)`

Root layouts (`layouts/*`) and standalone pages (`modules/*` without `@extends`) are automatically wrapped into `resources/views/_system/app.html` during SSR compilation — no manual directives are required.

### Next steps

See all declaration directives in [Declarations](declarations).
