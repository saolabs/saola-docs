---
title: Declarations
description: Top-of-file declarations (@import, @use, @props, @state, @computed, @const, @let, @asset) and view directives.
---

# Declarations

All view declarations in `.sao` files belong at the **top of the file**, outside `<script>` and `<template>`. Keeping declarations in one place ensures SSR, TypeScript/JS and native codegen read identical metadata.

## Standard group order

Place declaration groups in this order, separated by a blank line:

1. **Child views**: `@use`
2. **JS/TS modules**: `@import`
3. **Declarations**: `@props`, then `@state`/`@computed`, then `@const`/`@let`/`@asset`
4. **View-level directives**: `@await`, `@useAuth`, `@cache(...)`

## Imports and child views

| Directive | Purpose | Example |
|---|---|---|
| `@use(<path> as Name)` | Import a local `.sao` component | `@use(__component__ + 'nav' as DocsNav)` |
| `@use saolaui::{ ... }` | Import components from a UI library crate | `@use saolaui::{ Theme, Scaffold, Button }` |
| `@import( ... from '...' )` | Import JS/TS symbols or types | `@import({ money } from '@web/lib/format')` |

Use `@import(type { Row } from './types')` when importing TypeScript-only types; SSR skips JS imports automatically.

## `@props` (read-only inputs)

Use `@props` for data passed from a Rust `SaolaPage` handler or from a parent view/component. Always provide explicit types and defaults so native builds can render immediately before async fetches resolve:

```sao
@props {
    title: string = '',
    items: Item[] = [],
    active: boolean = false
}
```

Single-prop form (`@prop`, parentheses optional):

```sao
@prop title: string = 'Saola'
```

## `@state` and `@computed`

`@state` declares reactive state and automatically generates a `set<Name>` setter:

```sao
@state open: boolean = false
@state query: string = ''
@computed filteredCount: number = items.filter((i) => i.name.includes(query)).length
```

- Mutate state using `setOpen(!open)` or `setQuery(event.target.value)`. A setter takes the new value, not a function.
- Inside `<script setup>`, reading a `@computed` value reads its current getter automatically.

## `@const`, `@let` and `@asset`

```sao
@const PAGE_SIZE: number = 20
@asset logo = 'images/logo.png'
```

## View-level directives (`@await`, `@useAuth`, `@cache`)

Place `@await` after the declarations on a page that receives async data from a handler or needs `SaolaPageData` loading on native targets.

`@useAuth` redraws the view when the reader signs in or out. `@cache` sets how long the web client keeps the page after the reader leaves it, in milliseconds: `@cache({ ttl: 60000 })`, or `@cache(false)` to drop it at once. The default is ten minutes.
