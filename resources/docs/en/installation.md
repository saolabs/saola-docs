---
title: Installation
description: Prerequisites, creating a Laravel for Rust project, adding Saola Kit and running your first build.
---

# Installation

This guide walks through setting up a new Saola project on Laravel for Rust and compiling your first web and multi-platform targets.

## Prerequisites

Install these tools on your machine:

- **Rust & Cargo**: `rustup` with Rust 1.99+ (edition 2024).
- **Node.js**: Node.js 22.12+ (for Vite and `@saolabs/builder`).
- **Laravel CLI**: `cargo install laravel-cli`
- **Saola Compiler**: `cargo install saola-compiler` (provides `rust-saoc`).
- **Desktop (Tauri)**: Xcode Command Line Tools on macOS; WebKitGTK + `build-essential` on Linux; WebView2 + MSVC Build Tools on Windows.
- **Apple Native (iOS & macOS)**: macOS with Xcode installed.
- **Android Native (Compose)**: JDK 21 and Android SDK (`ANDROID_HOME` configured).

## Step 1: Create the app and add `saola-kit`

```bash
laravel new my-app --rust
cd my-app
```

```bash
cargo add saola-kit --features page,tokens
```

Register `SaolaServiceProvider` in `src/app.rs` right after `Application::configure()`:

```rust
.with_providers(|providers| {
    providers.add(saola_kit::SaolaServiceProvider::new());
})
```

Run the installer to scaffold `src/saola.rs`, default contexts, `.sao` starter views, and `resources/views/_system/app.html`:

```bash
cargo run -- saola:install
```

If you use Claude Code, Codex or Cursor, run `cargo run -- saola:agents` right after this step: see [Working with AI coding agents](ai-agents).

If your database uses sessions or migrations, configure `DATABASE_URL` in `.env` and run:

```bash
cargo run -- migrate
```

## Step 2: Initialize `sao.config.json`

Use `saola:config:init` to generate a multi-platform configuration instead of writing JSON by hand:

```bash
cargo run -- saola:config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

Inspect the resolved app and target matrix at any time:

```bash
cargo run -- saola:config:show
```

## Step 3: Install frontend dependencies & scaffold platforms

```bash
cargo run -- saola:add web native
cargo run -- saola:platform:init
```

## Step 4: Build and run locally

```bash
cargo run -- saola:build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

Open `http://127.0.0.1:8000` in your browser to see your SSR + hydrated `.sao` application.
