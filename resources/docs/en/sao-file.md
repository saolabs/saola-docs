---
title: The .sao File
description: Complete guide to .sao view structure: declaration order, shorthand syntax, @props/@state/@computed, TypeScript script setup, templates, layouts, and cross-platform rules.
---

# The .sao File

Each `.sao` file defines a screen (`modules/*`), layout (`layouts/*`), or reusable component (`components/*`). The `rust-saoc` compiler reads a single `.sao` file and emits:
- **MiniJinja** templates for Rust SSR.
- **TypeScript/JS** modules for browser hydration and SPA navigation (`@saolabs/client`).
- **SwiftUI** (iOS/macOS), **Jetpack Compose** (Android), and **Rust desktop** views (when native targets are enabled).

## Anatomy of a `.sao` file

```sao
@use saolaui::{ Theme, Surface, TextField, Button }
@use __component__ + 'todo-item' as TodoItem

@import { formatDate } from '../utils/date'

@props {
    initialItems: Todo[] = [],
    filter: string = 'all'
}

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

function toggle(id: number): void {
    setItems(items.map((t) => (t.id === id ? { ...t, done: !t.done } : t)))
}
</script>

<template>
    @extends(__layout__ + 'site', { seo: seo, tab: 'todos' })
    @section('meta:title', 'Todos — ' + trans('web.name'))
    @section('meta:description', 'Cross-platform task list')
    @block('content')
        <Surface padding="md" shape="lg" :border="true">
            <form @submit.prevent(add())>
                <TextField placeholder="New task" :value="draft" @input(setDraft($event)) />
                <Button variant="filled" @click(add())>Add</Button>
            </form>
            <p>{{ remaining }} tasks left</p>
            <ul>
                <TodoItem #foreach="items as item" #key="item.id" :item="item" @toggle(toggle(item.id)) />
            </ul>
        </Surface>
    @endblock
</template>
```

## Top-of-file declaration order

All declarations live **outside** `<script setup>` and `<template>`, in this order:

1. **Child views**: `@use saolaui::{ ... }` or `@use __component__ + 'card' as Card` (supports both parenthesized and bare forms).
2. **JS/TS imports**: `@import { fn } from '../app/helpers'` (never write `import ...` inside `<script setup>`).
3. **Inputs (`@props`)**: `@props { name: string = 'x' }` or single-line `@prop title: string = ''`. *(Legacy `@vars` still compiles, but migrate to `@props` when editing.)*
4. **State & Computed**: `@state count: number = 0` automatically generates `setCount(next)` (or `setCount((prev) => prev + 1)`). `@computed total: number = count * 2` recomputes when dependencies change.
5. **Constants & assets**: `@const`, `@let`, `@asset`.
6. **View-level directives**: `@await` (wait for Rust page payload on SPA navigation), `@useAuth` (inject current auth state), `@cache`.

## `<script setup lang="ts">` rules (SaolaScript)

- Only place **functions** and **lifecycle hooks** (`mounted()`, `unmounted()`, `updated()`) here. Omit `<script setup>` if the view has no custom functions.
- Always type parameters and return values; avoid `any`.
- **Never touch DOM or browser globals** (`window`, `document`, `localStorage`, `fetch`) in shared `.sao` code because it also compiles to SwiftUI/Compose. Use:
  - `@state` / `@bind` for UI state.
  - `App.Http`, `App.Router`, `App.Storage`, `App.Store`, `App.Auth`, `App.Helper`, `App.Native`.
  - Put browser-only code in `<script web setup>` or a `*.web.ts` file and verify with `saola check`. For the other platforms see [Native Bridges](native-bridges).

## Layouts, blocks, and SEO meta

- **Extend a layout**: `@extends(__layout__ + 'site', { seo: seo, tab: 'home' })` (parentheses optional).
- **Fill slots**: `@block('content') ... @endblock` pairs with `@useBlock('content')` in the layout.
- **SEO `<head>` tags**: `@section('meta:title', ...)`, `@section('meta:description', ...)`, `@section('meta:canonical', seo.canonical)`.
- **Automatic role inference**: Do not write `@viewtype`. The compiler infers **layout** (extended via `@extends`), **page** (served by a route), or **component** (used via `@use`).
- Root layouts (`layouts/*`) and standalone pages automatically wrap into `resources/views/_system/app.html` during SSR.

## Lint & type-check before building

```bash
saola check
```

This one command looks for DOM use and syntax problems in every view, then type-checks the shared code. Name a file or folder to check only that part:

```bash
saola check resources/saola/web/views/modules/todos
```
