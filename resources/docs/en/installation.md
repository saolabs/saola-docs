---
title: Installation
description: Install Saola according to your target: Web-only (SSR/SPA/SEO), Web + Tauri/Electron, or full True Native (SwiftUI & Compose), plus when saola-ui is optional vs required.
---

# Installation

You do not need to install mobile SDKs or `saola-ui` for every project. Pick the path that matches what you are shipping — each path has its own dependencies and step count:

| Goal | Extra system tools | `saola-ui` | Key setup commands |
|---|---|---|---|
| **1. Web only** (SSR + SPA + SEO) | Rust + Node.js | **Optional** (use plain HTML/CSS, Tailwind…) | `saola:add web` |
| **2. Web + Tauri / Electron** (Desktop & WebView Mobile) | Rust + Node.js + Tauri OS deps *(or Node only for Electron)* | **Optional** (reuses your web UI) | `saola:add web native` *(or `electron`)* |
| **3. Web + True Native** (SwiftUI & Jetpack Compose) | Rust + Node.js + Xcode (Apple) + JDK 21 & Android SDK/NDK | **Recommended/Needed** (`saola-ui` maps to SwiftUI/Compose) | `cargo add saola-ui`, `--preset native`, `saola:add web native ios android`, `saola:platform:init` |

## Shared prerequisites

- **Rust & Cargo**: `rustup` with Rust 1.99+ (edition 2024).
- **Node.js**: Node.js 22.12+ (for Vite, `@saolabs/client`, and `@saolabs/builder`).
- **Laravel CLI**: `cargo install laravel-cli`
- **Saola Compiler**: `cargo install saola-compiler` (provides `rust-saoc`).
- **VS Code Extension (recommended)**: Install [Saola for VS Code](https://marketplace.visualstudio.com/items?itemName=saolabs.saola-language-support) (`code --install-extension saolabs.saola-language-support`).

*(Only if targeting Desktop/Mobile)*:
- **Desktop (Tauri)**: Xcode Command Line Tools on macOS; WebKitGTK + `build-essential` on Linux; WebView2 + MSVC Build Tools on Windows.
- **Apple Native (iOS & macOS)**: macOS with Xcode installed.
- **Android Native (Compose or Tauri Android)**: JDK 17/21, Android SDK, and NDK (`JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`).

---

## Base setup (shared across all paths)

### 1. Create the app and add `saola-kit`

```bash
laravel new my-app --rust
cd my-app
cargo add saola-kit --features page,tokens
```

Register `SaolaServiceProvider` in `src/app.rs` right after `Application::configure()`:

```rust
.with_providers(|providers| {
    providers.add(saola_kit::SaolaServiceProvider::new());
})
```

### 2. Scaffold the Saola skeleton

```bash
cargo run -- saola:install
```

This creates `src/saola.rs`, default contexts, starter `.sao` views, and `resources/views/_system/app.html`.

- If you use Claude Code, Codex, or Cursor, run `cargo run -- saola:agents`: see [Working with AI coding agents](ai-agents).
- If your app uses database sessions or migrations, configure `DATABASE_URL` in `.env` and run:
  ```bash
  cargo run -- migrate
  ```

Now pick **one of the 3 paths** below based on your target.

---

## Path 1: Web only (SSR + SPA + SEO)

Best when you only need a website with **MiniJinja SSR**, **SPA hydration**, **SEO**, or a static SPA dist. You **do not** need `saola-ui`, Tauri, Xcode, Android SDK, or `saola:platform:init`.

### Step 1: Install Web frontend tooling

```bash
cargo run -- saola:add web
```

This installs `package.json` (`type: module`), `saola-compiler`, `@saolabs/client`, `@saolabs/builder`, and `vite`. Write `.sao` views with standard HTML/CSS or Tailwind CSS as you prefer.

### Step 2: Build and serve locally

```bash
cargo run -- saola:build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

Open `http://127.0.0.1:8000` to see your `.sao` pages server-rendered on the first byte and hydrated into a smooth SPA.

---

## Path 2: Web + Desktop / Mobile via Tauri (or Electron)

Best when you want to package your Web UI (HTML/CSS/Tailwind or `saola-ui`) as a Desktop app (`Windows / macOS / Linux`) or WebView mobile app via `sao-dist`. `saola-ui` is **still optional**.

### Step 1: Initialize `sao.config.json` (`default` or `unified` preset)

```bash
cargo run -- saola:config:init \
  --preset default \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

*(Use `--preset unified` if you want Web and Desktop/Mobile to share the `web` context.)*

### Step 2: Add Web + Packaging Shell

- **Using Tauri (default)**:
  ```bash
  cargo run -- saola:add web native
  # Also add Tauri iOS/Android mobile targets if needed:
  # cargo run -- saola:add web native ios android
  ```
  This installs `@tauri-apps/cli`, initializes `platforms/tauri/src-tauri`, and wires `saola-tauri` for OS Keychain/Keystore Bearer token storage.
- **Or using Electron** (requires only Node.js):
  ```bash
  cargo run -- saola:app:target main desktop --engine electron
  cargo run -- saola:add web electron
  ```

### Step 3: Build Web and Desktop

```bash
cargo run -- saola:build web
cargo run -- saola:build desktop
```

See [Desktop](desktop) for running `tauri dev` and building release installers.

---

## Path 3: Web + True Native (SwiftUI, Jetpack Compose & Rust Desktop)

Best when you want `.sao` views compiled directly to **SwiftUI** (iOS/macOS), **Jetpack Compose** (Android), and **Rust desktop** with **zero WebView**.

### Step 1: Add `saola-ui`

Add `saola-ui` so `@use saolaui::{ ... }` components compile consistently to Web CSS, SwiftUI, Jetpack Compose, and Rust desktop:

```bash
cargo add saola-ui
```

### Step 2: Initialize `sao.config.json` with `--preset native`

```bash
cargo run -- saola:config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

Inspect the resolved target matrix:

```bash
cargo run -- saola:config:show
```

### Step 3: Install dependencies & scaffold native platforms

```bash
cargo run -- saola:add web native ios android
cargo run -- saola:platform:init
```

### Step 4: Build and run

```bash
cargo run -- saola:build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

And build native targets:

```bash
cargo run -- saola:build main:ios
cargo run -- saola:build main:android
cargo run -- saola:build main:macos
```

---

## Optional: Adding `saola-ui` to Web or Tauri/Electron

If you started with **Path 1** or **Path 2** and later want the 77 built-in adaptive components (`Theme`, `Scaffold`, `Menu`, `Modal`, `NavBar`...), simply run:

```bash
cargo add saola-ui
```

Then import them with `@use saolaui::{ Theme, Scaffold, Button }` in `.sao`; `saola:build` will automatically discover and bundle `saola-ui` CSS.
