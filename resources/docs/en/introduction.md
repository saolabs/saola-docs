---
title: Introduction
description: What Saola is, its advantages in SSR, SPA hydration, SEO, real-world benchmarks, and how to adopt it progressively from Web to Tauri/Electron and True Native.
---

# Introduction

**Saola** is an end-to-end application ecosystem built on **Laravel for Rust**. Instead of splitting your backend API, SSR/SPA web frontend, desktop wrapper, and mobile apps into separate repositories, Saola lets you build everything in **one unified Rust + `.sao` codebase** — while **installing only the pieces your target needs**.

![Saola ecosystem overview and 3 adoption paths](/images/ecosystem-overview.svg)

## Why Saola? (6 core advantages)

1. **Instant SSR + Zero-flicker SPA Hydration**:
   - On the web, Rust renders full HTML with **MiniJinja** on the very first byte (never an empty shell like client-only SPAs).
   - `@saolabs/client` then hydrates the existing DOM in-place — attaching event listeners and restoring `@state`/`@computed` with **no Virtual DOM overhead**.
2. **Built-in SEO from the ground up**:
   - Every GET web route returns real HTML to search crawlers, with `@section('meta:title' | 'meta:description' | 'meta:canonical')`.
   - Automatically emits `<link rel="alternate" hreflang="...">` for multi-language sites, `/sitemap.xml`, `robots.txt`, and semantic `<a href>` links.
3. **Laravel Ergonomics at Rust Speed (`saola-kit`)**:
   - Full backend toolkit: multi-context isolation (`web`, `admin`, `api`), modular `SaolaModule` slices, typed `SaolaPage` payloads, Repositories & Masks, RBAC permissions, Sanctum tokens, Mail, migrations, and queues — compiled into a single fast Rust binary.
4. **Compile-time URL, Route & Auth Safety**:
   - Hardcoded internal URLs are disallowed; navigation uses named routes (`href('todos.index')`).
   - Web SSR uses **Cookie + CSRF** automatically, while packaged targets (`sao-dist` for static SPA, Tauri, Electron, or True Native) switch automatically to **Bearer tokens** stored in OS secure storage.
5. **Target & UI Freedom (`saola-ui` is optional)**:
   - **Web only** or **Web + Tauri/Electron**: use plain HTML/CSS, Tailwind CSS, or any web styling — **no `saola-ui` required**, and no Xcode or Android SDK needed.
   - **True Native (Zero WebView)**: add `saola-ui` + `saola-native` to compile `.sao`, CSS, and TypeScript directly to **SwiftUI** (iOS/macOS), **Jetpack Compose** (Android), and **Rust desktop**.
6. **Lean Runtime & High Performance**:
   - Without Virtual DOM bloat, Saola ships less than half the JavaScript of React 19 and uses a fraction of the script CPU time on initial load.

## How SSR + Hydration + SPA works

![MiniJinja SSR + SPA Hydration flow vs traditional CSR](/images/ssr-hydration-flow.svg)

- **First request (Cold load)**: The Rust server computes data and renders complete HTML via MiniJinja. The browser paints immediately (**0 extra API round-trips** after load), and search bots see full HTML content.
- **Subsequent navigation (SPA)**: Once hydrated in-place, in-context navigation fetches only a compact JSON envelope (`{ data, view?, auth?, i18n? }`) and updates the DOM reactively.

## Real-world Benchmarks (Saola vs React 19 vs Vue 3 vs Astro 5)

Measured on the same feature-complete benchmark app (shared fixtures, CSS, and a real Laravel API backend; gzip production builds; median across runs in Chrome):

![Performance comparison: Saola vs React 19 and Vue 3](/images/benchmark-summary.svg)

### Cold Load (gzip)

| Metric | Saola (SSR + Hydrate) | React 19 | Vue 3 | Astro 5 |
|---|---|---|---|---|
| **First Contentful Paint (`/`)** | **88 ms** | 100 ms | 92 ms | 60 ms |
| **JS Transferred (gzip)** | **107.77 KB** | 228.23 KB | 190.57 KB | 5.41 KB |
| **Total Transferred (gzip)** | **233.81 KB** | 316.28 KB | 278.61 KB | 100.69 KB |
| **JS Heap after load** | **2.81 MB** | 4.41 MB | 4.16 MB | 1.25 MB |
| **Script CPU time** | **1.44 ms** | 16.64 ms | 8.36 ms | 1.18 ms |
| **FCP 25-row Data Page (`/examples/grid`)** | **88 ms** | 96 ms | 112 ms | 60 ms |
| **Extra API calls after `/examples/grid` load** | **0** | 1 | 1 | 1 |

### Interactions (median `DOM updated / animation frame observed`)

| Operation | Saola | React 19 | Vue 3 | Astro 5 |
|---|---|---|---|---|
| **Home ♥ like ×500 (client-only)** | **0.1 / 16.7 ms** | 0.3 / 16.7 ms | 0.2 / 16.7 ms | 0.1 / 16.7 ms |
| **Todo add ×30 (real Laravel API)** | **7.7 / 16.7 ms** | 13.0 / 16.7 ms | 13.6 / 16.7 ms | 13.7 / 16.7 ms |
| **Todo toggle ×30 (real Laravel API)** | **7.5 / 16.7 ms** | 12.2 / 16.7 ms | 12.7 / 16.7 ms | 13.3 / 16.7 ms |
| **Reverse 500 cards ×5 (client-only)** | **2.7 / 27.3 ms** | 4.4 / 22.8 ms | 6.7 / 28.1 ms | 7.0 / 27.9 ms |

> Source: `platform-benchmark/BENCHMARK_REPORT.md` (measured 2026-11-21, production builds, CPU ×1, Chrome 157, real Laravel API backend).

## One codebase — every target

![One .sao file compiling to Web, Desktop, iOS and Android](/images/hero-platforms.png)

| Capability | Traditional Split Stack | Saola Ecosystem |
|---|---|---|
| **Backend & API** | Separate Node/Go/Rails server | Built on **Laravel for Rust** (`saola-kit`) |
| **Web SEO & Speed** | Separate Next/Nuxt/Vite app | **MiniJinja SSR** + instant **SPA hydration** |
| **Desktop / WebView Apps** | Custom Electron/Tauri wiring per route | Any context packaged via `sao-dist` (**Windows / macOS / Linux**) |
| **True Native Mobile** | Separate React Native / Flutter / Swift + Kotlin teams | **Zero WebView**: `.sao` compiles directly to **SwiftUI** & **Jetpack Compose** |
| **Routes, Auth & i18n** | Duplicated client configs & hardcoded URLs | Shared named routes, Cookie+CSRF / Bearer auto-switch, single `lang/` store |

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

- Follow the setup path that matches your goal (**Web only**, **Web + Tauri/Electron**, or **True Native**) in [Installation](installation).
- Understand the system layout in [Architecture](architecture) and [SSR & Hydration](ssr).
- Learn how Rust serves contexts and modules in [Contexts](contexts) and [URL & Route Rules](url-and-routes).
- Master the `.sao` syntax in [The .sao File](sao-file), then explore [Saola UI](saola-ui), [Desktop](desktop), and [Native Apps](native).
