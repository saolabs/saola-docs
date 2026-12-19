---
title: Introduction
description: Why Saola exists and how one Rust + .sao codebase ships SSR web apps, desktop installers, and true native iOS & Android binaries.
---

# Introduction

Saola is an end-to-end application ecosystem built on **Laravel for Rust**. Instead of maintaining separate codebases for a backend API, a web frontend, a desktop wrapper, and iOS/Android mobile apps, you build your entire product in **one unified Rust + `.sao` codebase**.

## Why one codebase?

| Capability | Traditional Split Stack | Saola Ecosystem |
|---|---|---|
| Backend & API | Separate Node/Go/Rails server | Built on **Laravel for Rust** (`saola-kit`) |
| Web SEO & Speed | Separate Next/Nuxt/Vite app | **MiniJinja SSR** + instant **SPA hydration** |
| Mobile Apps | Separate React Native / Flutter / Swift + Kotlin teams | **Zero WebView**: `.sao` compiles directly to **SwiftUI** & **Jetpack Compose** |
| Desktop Apps | Custom Electron/Tauri wiring per route | Same contexts packaged via `sao-dist` (**Windows / macOS / Linux**) |
| Routes, Auth & i18n | Duplicated client configs & hardcoded URLs | Shared named routes, Cookie+CSRF / Bearer auto-switch, single `lang/` store |

## The 6 pillars of Saola

1. **`saola-kit` (Rust Backend & Contexts)** — Organizes your app into contexts (`web`, `admin`, `api`), modular feature slices (`SaolaModule`), typed `SaolaPage` responses, repositories/masks, RBAC permissions, Sanctum tokens, mail, and `saola:*` CLI commands.
2. **`.sao` View Language** — Write each screen once with declarative `@use`, `@prop`, `@state`, `@computed`, HTML-like templates, and a typed TypeScript subset.
3. **`rust-saoc` (`saola-compiler`)** — One compiler targeting **MiniJinja** (SSR), **TypeScript/JS** (browser SPA), **SwiftUI** (iOS & macOS), and **Jetpack Compose** (Android).
4. **`saola-ui`** — 76 adaptive UI components (`Theme`, `Scaffold`, `Button`, `TextField`, `SearchField`, `Menu`, `Modal`, `NavBar`...) defined by one spec with matching implementations for Web, SwiftUI, Compose, and Rust desktop.
5. **`@saolabs/client` (Web Runtime)** — Lightweight browser engine handling SSR hydration, history/hash SPA routing, reactive state, HTTP services, and client-side i18n.
6. **`saola-native` (Native Runtime & Bridges)** — Swift, Kotlin, and Rust libraries providing `SaolaRouter`, `SaolaHttp`, OS Keychain / EncryptedPrefs auth, biometrics, camera, file pickers, and `jsmod`.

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

### Step 3: Build & ship every target

```bash
cargo run -- saola:build web          # SSR MiniJinja + Vite SPA bundle
cargo run -- saola:build main:desktop # Desktop bundle (Windows / macOS / Linux)
cargo run -- saola:build main:ios     # True native SwiftUI iOS binary
cargo run -- saola:build main:android # True native Jetpack Compose Android APK
```

## Recommended reading path

- Understand the system layout in [Architecture](architecture) and create your first workspace in [Installation](installation).
- Learn how Rust serves contexts and modules in [Contexts](contexts) and [URL & Route Rules](url-and-routes).
- Master the `.sao` syntax in [The .sao File](sao-file), then explore [Saola UI](saola-ui) and [Native Apps](native).
