---
title: Introduction
description: Technical overview of the Saola ecosystem: the 6 pillars, SSR/SPA hydration flow, and the lifecycle of one screen from Rust to Web, Desktop, and Native.
---

# Introduction

**Saola** is an end-to-end application ecosystem built on **Laravel for Rust**. You build your backend and UI in **one unified Rust + `.sao` codebase**, while **installing only the layers your target needs** for Web, Tauri/Electron, or True Native.

![Saola ecosystem overview and 3 adoption paths](/images/ecosystem-overview.svg)

## The 6 pillars (adopt what you need)

| Piece | Role | When do you need it? |
|---|---|---|
| **`saola-kit`** | Rust backend, Contexts (`web`, `admin`, `api`), `SaolaModule`, `SaolaPage`, MiniJinja SSR, Auth/RBAC, `saola:*` CLI | **Always** (core foundation) |
| **`.sao` & `rust-saoc`** | Write views once (`@prop`, `@state`, `@computed`, templates, typed TS) and compile to targets | **Always** when using `.sao` views |
| **`@saolabs/client`** | Browser runtime: SSR hydration, history/hash router, reactive state, HTTP & i18n | **Web, Tauri & Electron** |
| **`saola-ui`** | 77 adaptive UI components (`Theme`, `Scaffold`, `Button`, `Menu`...) from one JSON spec | **Optional** for Web/Tauri/Electron; **used for True Native** |
| **`saola-tauri` / `@saolabs/electron`** | OS secure storage bridges & app shell packaging | **When packaging with Tauri or Electron** |
| **`saola-native`** | Native Swift, Kotlin & Rust desktop runtime (`SaolaRouter`, `SaolaHttp`, Keychain, biometrics...) | **When building True Native** (SwiftUI / Compose) |

## How SSR + Hydration + SPA works

![MiniJinja SSR + SPA Hydration flow vs traditional CSR](/images/ssr-hydration-flow.svg)

1. **First request (SSR)**: The Rust server renders complete HTML via MiniJinja with `@section('meta:...')`, `hreflang`, `/sitemap.xml`, and `robots.txt` for SEO. The browser paints immediately with zero extra API round-trips.
2. **In-place Hydration**: `@saolabs/client` attaches event listeners and restores `@state`/`@computed` directly onto the existing DOM (no Virtual DOM overhead).
3. **SPA Navigation & Packaging**: In-context navigation fetches only a compact JSON envelope (`{ data, view?, auth?, i18n? }`). When packaged via `sao-dist` (static SPA, Tauri, Electron, or True Native), the client switches automatically from **Cookie + CSRF** to **Bearer tokens** in OS secure storage.

## Lifecycle of one screen

### Step 1: Register a module & named route in Rust

```rust
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

pub struct Todos;

impl SaolaModule for Todos {
    fn name(&self) -> &'static str { "todos" }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/todos", index)
                .name("todos.index")
                .page("web.modules.todos.index");
        }
    }
}
```

### Step 2: Write the `.sao` view once

For Web or Tauri/Electron, you can use plain HTML/CSS or Tailwind. The example below uses `saola-ui` so the same view also compiles to True Native:

```sao
@use saolaui::{ Surface, TextField, Button }

@prop initialTodos: Todo[] = []
@state todos: Todo[] = initialTodos
@state draft: string = ''

<script setup lang="ts">
function addTodo(): void {
    const title = draft.trim()
    if (!title) return
    setTodos([...todos, { id: Date.now(), title }])
    setDraft('')
}
</script>

<template>
    <Surface padding="md" shape="lg" :border="true">
        <form @submit.prevent(addTodo())>
            <TextField placeholder="New task" :value="draft" @input(setDraft($event)) />
            <Button variant="filled" @click(addTodo())>Add</Button>
        </form>
        <ul>
            <li #foreach="todos as todo" #key="todo.id">{{ todo.title }}</li>
        </ul>
    </Surface>
</template>
```

### Step 3: Build only the targets you want

```bash
cargo run -- saola:build web          # SSR MiniJinja + Vite SPA bundle
cargo run -- saola:build main:desktop # Desktop app (Tauri/Electron or Rust native)
cargo run -- saola:build main:ios     # iOS app (Tauri or true native SwiftUI)
cargo run -- saola:build main:android # Android app (Tauri or true native Jetpack Compose)
```

## Recommended reading path

- Pick your setup path (**Web only**, **Web + Tauri/Electron**, or **True Native**) in [Installation](installation).
- Understand the system layout in [Architecture](architecture) and [SSR & Hydration](ssr).
- Learn how Rust serves contexts and modules in [Contexts](contexts) and [URL & Route Rules](url-and-routes).
- Master the `.sao` syntax in [The .sao File](sao-file), then explore [Saola UI](saola-ui), [Desktop](desktop), and [Native Apps](native).
