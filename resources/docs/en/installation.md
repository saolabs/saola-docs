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

## Environment setup by OS

Before creating a project, install **Rust 1.99+** (edition 2024), **Node.js 22.12+**, **Laravel CLI** (`laravel`), and **Saola Compiler** (`rust-saoc`).

### macOS

```bash
# 1. Xcode Command Line Tools (required for C/Rust toolchain and Tauri)
xcode-select --install

# 2. Rust & Cargo (1.99+)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# 3. Node.js 22.12+ (via Homebrew or nodejs.org)
brew install node@22

# 4. Laravel CLI (installs binary into ~/.laravel/bin)
curl -fsSL https://laravel.com/install.sh | sh

# 5. Saola Compiler (provides rust-saoc)
cargo install saola-compiler
```

- **For Apple Native (iOS & macOS)**: also install **Xcode** from the Mac App Store.
- **For Android**: install **JDK 17/21** (`brew install openjdk@21`) and **Android Studio / SDK + NDK** (`ANDROID_HOME`, `NDK_HOME`).

### Windows (PowerShell)

```powershell
# 1. Microsoft C++ Build Tools (select "Desktop development with C++")
winget install Microsoft.VisualStudio.2022.BuildTools

# 2. Rust & Cargo (1.99+)
winget install Rustlang.Rustup

# 3. Node.js 22.12+
winget install OpenJS.NodeJS.LTS

# 4. Laravel CLI
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

Open a new terminal window so `PATH` reloads, then install `saola-compiler`:

```powershell
cargo install saola-compiler
```

- **For Tauri Desktop**: Windows 10/11 includes **WebView2** (or install via `winget install Microsoft.EdgeWebView2Runtime`).
- **For Android**: install **JDK 17/21** and **Android Studio / SDK + NDK**, and set `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`.

### Linux (Ubuntu / Debian)

```bash
# 1. C compiler & OpenSSL headers for Rust
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev curl git

# 2. Rust & Cargo (1.99+)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# 3. Node.js 22.12+
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -
sudo apt install -y nodejs

# 4. Laravel CLI (installs binary into ~/.laravel/bin)
curl -fsSL https://laravel.com/install.sh | sh

# 5. Saola Compiler
cargo install saola-compiler
```

- **For Tauri Desktop on Linux**: also install WebKitGTK & GTK dependencies:
  ```bash
  sudo apt install -y libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev
  ```
- **For Android**: install **JDK 17/21** and **Android SDK + NDK** (`JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`).

### Verify your setup & install the VS Code Extension

Open a new terminal and verify all 4 commands work:

```bash
rustc --version      # >= 1.99.0
node --version       # >= v22.12.0
laravel --version    # Laravel CLI
rust-saoc --version  # saola-compiler
```

Install the official **[Saola for VS Code](https://marketplace.visualstudio.com/items?itemName=saolabs.saola-language-support)** extension:

```bash
code --install-extension saolabs.saola-language-support
```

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
