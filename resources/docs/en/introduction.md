---
title: Introduction
description: Overview of the Saola ecosystem, its key advantages (SSR, SPA hydration, SEO, route/auth safety), and how to adopt only the pieces you need from Web to Tauri/Electron and True Native.
---

# Introduction

Saola is an end-to-end application ecosystem built on **Laravel for Rust**. Instead of stitching together a separate backend API, web frontend, desktop wrapper, and iOS/Android apps, you build your product in **one unified Rust + `.sao` codebase** — while **installing only what your target needs** (Web-only, Tauri/Electron packaging, or True Native).

## Key advantages of the Saola ecosystem

- **Instant SSR + Seamless SPA Hydration**: On the web, Rust renders full HTML with **MiniJinja** on the very first byte for fast First Contentful Paint. `@saolabs/client` then attaches listeners and restores state directly onto the existing DOM (zero flicker, no heavy Virtual DOM) for smooth SPA navigation.
- **Built-in SEO**: Every GET web route returns real HTML to search crawlers, with `@section('meta:title' | 'meta:description' | 'meta:canonical')`, automatic `hreflang` alternates for i18n, `/sitemap.xml`, `robots.txt`, and semantic `<a href>` links.
- **Laravel Ergonomics at Rust Speed (`saola-kit`)**: Multi-context isolation (`web`, `admin`, `api`), modular feature slices (`SaolaModule`), typed `SaolaPage` payloads, Repositories & Masks, RBAC permissions, Sanctum tokens, Mail, migrations, and queues — compiled into a single fast Rust binary.
- **Compile-time Route, URL & Auth Safety**: Hardcoded internal URLs are disallowed; navigation uses named routes (`href('todos.index')`). Web SSR uses Cookie + CSRF automatically, while packaged targets (`sao-dist` for static SPA, Tauri, Electron, or Native) switch automatically to Bearer tokens stored in OS secure storage.
- **Progressive Target Adoption**:
  - **Web only**: SSR + SPA + SEO (or static SPA via `sao-dist`). No Xcode, Android SDK, or `saola-ui` required.
  - **Web + Desktop/Mobile via Tauri or Electron**: Packages any web context with `sao-dist` and OS keychain bridges (`saola-tauri` / `@saolabs/electron`), keeping all your existing HTML/CSS/Tailwind views.
  - **True Native (Zero WebView)**: Compiles `.sao`, CSS, and TypeScript directly to **SwiftUI** (iOS & macOS), **Jetpack Compose** (Android), and **Rust desktop** (`saola-native` + `saola-ui`).
- **No forced `saola-ui` for Web & Tauri/Electron**: For Web or Tauri/Electron apps, you can write plain HTML/CSS, Tailwind, or any web styling. Add `saola-ui` only when you want its 77 adaptive components or when targeting **True Native**.

## Traditional Split Stack vs. Saola

| Capability | Traditional Split Stack | Saola Ecosystem |
|---|---|---|
| Backend & API | Separate Node/Go/Rails server | Built on **Laravel for Rust** (`saola-kit`) |
| Web SEO & Speed | Separate Next/Nuxt/Vite app | **MiniJinja SSR** + instant **SPA hydration** |
| Desktop / WebView Apps | Custom Electron/Tauri wiring per route | Any context packaged via `sao-dist` (**Windows / macOS / Linux**) |
| True Native Mobile | Separate React Native / Flutter / Swift + Kotlin teams | **Zero WebView**: `.sao` compiles directly to **SwiftUI** & **Jetpack Compose** |
| Routes, Auth & i18n | Duplicated client configs & hardcoded URLs | Shared named routes, Cookie+CSRF / Bearer auto-switch, single `lang/` store |

## The 6 pillars (adopt what you need)

| Piece | Role | When do you need it? |
|---|---|---|
| **`saola-kit`** | Rust backend, Contexts, `SaolaModule`, `SaolaPage`, MiniJinja SSR, Auth/RBAC, `saola:*` CLI | **Always** (core foundation) |
| **`.sao` & `rust-saoc`** | Write views once (`@prop`, `@state`, `@computed`, templates, typed TS) and compile to targets | **Always** when using `.sao` views |
| **`@saolabs/client`** | Browser runtime: SSR hydration, history/hash router, reactive state, HTTP & i18n | **Web, Tauri & Electron** |
| **`saola-ui`** | 77 adaptive UI components (`Theme`, `Scaffold`, `Button`, `Menu`...) from one spec | **Optional** for Web/Tauri/Electron; **used for True Native** |
| **`saola-tauri` / `@saolabs/electron`** | OS secure storage bridges & app shell packaging | **When packaging with Tauri or Electron** |
| **`saola-native`** | Native Swift, Kotlin & Rust desktop runtime (`SaolaRouter`, `SaolaHttp`, Keychain, biometrics...) | **When building True Native** (SwiftUI / Compose) |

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

For Web or Tauri/Electron, you can use standard HTML/CSS or `saola-ui`. The example below uses `saola-ui` so the same view also compiles to True Native:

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

- Follow the setup path that matches your goal (**Web only**, **Web + Tauri/Electron**, or **True Native**) in [Installation](installation).
- Understand the system layout in [Architecture](architecture) and [SSR & Hydration](ssr).
- Learn how Rust serves contexts and modules in [Contexts](contexts) and [URL & Route Rules](url-and-routes).
- Master the `.sao` syntax in [The .sao File](sao-file), then explore [Saola UI](saola-ui), [Desktop](desktop), and [Native Apps](native).
