---
title: Installation
description: Install Saola according to your target: Web-only (SSR/SPA/SEO), Web + Tauri/Electron, or full True Native (SwiftUI & Compose), plus when saola-ui is optional vs required.
---

# Installation

You do not need to install mobile SDKs or `saola-ui` for every project. Pick the path that matches what you are shipping — each path has its own dependencies and step count:

| Goal | Extra system tools | `saola-ui` | Key setup commands |
|---|---|---|---|
| **1. Web only** (SSR + SPA + SEO) | Rust + Node.js | **Optional** (use plain HTML/CSS, Tailwind…) | `saola add web` |
| **2. Web + Tauri / Electron** (Desktop & WebView Mobile) | Rust + Node.js + Tauri OS deps *(or Node only for Electron)* | **Optional** (reuses your web UI) | `saola add web native` *(or `electron`)* |
| **3. Web + True Native** (SwiftUI & Jetpack Compose) | Rust + Node.js + Xcode (Apple) + JDK 21 & Android SDK/NDK | **Recommended/Needed** (`saola-ui` maps to SwiftUI/Compose) | `cargo add saola-ui`, `--preset native`, `saola add web native ios android`, `saola platform:init` |

## Environment setup by OS

Before creating a project, install **Rust 1.99+** (edition 2024), **Node.js 22.12+**, **Laravel CLI** (`laravel`), and the **`saola` command** with its compiler `rust-saoc` (crate `saola-compiler`).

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

# 5. The saola command and the rust-saoc compiler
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

Open a new terminal window so `PATH` reloads, then install the `saola` command (the compiler comes with it):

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

# 5. The saola command and the rust-saoc compiler
cargo install saola-compiler
```

- **For Tauri Desktop on Linux**: also install WebKitGTK & GTK dependencies:
  ```bash
  sudo apt install -y libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev
  ```
- **For Android**: install **JDK 17/21** and **Android SDK + NDK** (`JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`).

### Verify your setup & install the VS Code Extension

Open a new terminal and verify all 5 commands work:

```bash
rustc --version      # >= 1.99.0
node --version       # >= v22.12.0
laravel --version    # Laravel CLI
rust-saoc --version  # the compiler
saola --version      # the saola command
```

> `saola` runs the `@saolabs/builder` each project pins in `package.json`. If an older `saola` from npm is still installed, remove it with `npm uninstall -g @saolabs/builder`. Where `saola` cannot be installed, write `cargo run -- saola:install` instead of `saola install`, and so on: see the [CLI Reference](cli-reference). Do not use `npx saola`: the npm package named `saola` is not part of this project.

Install the official **[Saola for VS Code](https://marketplace.visualstudio.com/items?itemName=saolabs.saola-language-support)** extension:

```bash
code --install-extension saolabs.saola-language-support
```

---

## Base setup (shared across all paths)

### 1. Create the app

```bash
saola new my-app
cd my-app
```

This creates a Laravel for Rust app, adds `saola-kit`, registers its provider and runs the `saola install` of step 2.

To do it step by step, or to add Saola to an app you already have:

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
saola install
```

This creates `src/saola.rs`, default contexts, starter `.sao` views, and `resources/views/_system/app.html`. It also writes the browser entry `resources/js/web.ts` and `vite.saola.ts`, adds both to the skeleton's `vite.config.ts`, and installs `SameOrigin`, which refuses writes sent by other websites. Files you already have are kept.

- If you use Claude Code, Codex, or Cursor, run `saola agents`: see [Working with AI coding agents](ai-agents).
- If your app uses database sessions or migrations, configure `DATABASE_URL` in `.env` and run:
  ```bash
  cargo run -- migrate
  ```

Now pick **one of the 3 paths** below based on your target.

---

## Path 1: Web only (SSR + SPA + SEO)

Best when you only need a website with **MiniJinja SSR**, **SPA hydration**, **SEO**, or a static SPA dist. You **do not** need `saola-ui`, Tauri, Xcode, Android SDK, or `saola platform:init`.

### Step 1: Install Web frontend tooling

```bash
saola add web
```

This installs `saola-compiler`, `@saolabs/client`, `@saolabs/builder`, and Vite when missing, adds the npm scripts `build:sao` and `dev:sao`, and lists the server-rendered views under `serverViews` in `sao.config.json` (created with the `default` preset if you have none). Write `.sao` views with standard HTML/CSS or Tailwind CSS as you prefer.

### Step 2: Develop, then build

```bash
npm run dev
```

This runs the server, the queue, the `.sao` compiler and Vite together. Saving a `.sao` file compiles it and reloads the page. To run the production build instead:

```bash
saola build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

Open the address the server prints (`http://127.0.0.1:8000`) to see your `.sao` pages server-rendered on the first byte and hydrated into a smooth SPA.

---

## Path 2: Web + Desktop / Mobile via Tauri (or Electron)

Best when you want to package your Web UI (HTML/CSS/Tailwind or `saola-ui`) as a Desktop app (`Windows / macOS / Linux`) or WebView mobile app via `saola dist`. `saola-ui` is **still optional**.

### Step 1: Initialize `sao.config.json` (`default` or `unified` preset)

```bash
saola config:init \
  --preset default \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

*(Use `--preset unified` if you want Web and Desktop/Mobile to share the `web` context.)*

### Step 2: Add Web + Packaging Shell

- **Using Tauri (default)**:
  ```bash
  saola add web native
  # Also add Tauri iOS/Android mobile targets if needed:
  # saola add web native ios android
  ```
  This installs `@tauri-apps/cli`, initializes `platforms/tauri/src-tauri`, and sets up `saola-tauri`: tokens in the OS Keychain/Keystore, links and Google sign-in in the person's own browser.
- **Or using Electron** (requires only Node.js):
  ```bash
  saola app:target main desktop --engine electron
  saola add web electron
  ```

### Step 3: Build Web and Desktop

```bash
saola build web
saola build desktop
```

Before a release, put your server's address in `.env.production`: see [Build & Release](build-release). See [Desktop](desktop) for running `tauri dev` and building release installers.

---

## Path 3: Web + True Native (SwiftUI & Jetpack Compose)

Best when you want `.sao` views compiled directly to **SwiftUI** (iOS/macOS) and **Jetpack Compose** (Android), with **zero WebView**.

### Step 1: Add `saola-ui`

Add `saola-ui` so `@use saolaui::{ ... }` components compile to Web CSS, SwiftUI and Jetpack Compose:

```bash
cargo add saola-ui
```

### Step 2: Initialize `sao.config.json` with `--preset native`

```bash
saola config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

On Windows and Linux this preset picks the `native` engine, which [most apps cannot use yet](desktop). Put them on Tauri:

```bash
saola app:target main windows --engine tauri
saola app:target main linux --engine tauri
```

Inspect the resolved target matrix:

```bash
saola config:show
```

### Step 3: Install dependencies & scaffold native platforms

```bash
saola add web native ios android
saola platform:init
```

### Step 4: Build and run

```bash
saola build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

And build native targets:

```bash
saola build main:ios
saola build main:android
saola build main:macos
```

---

## Optional: Adding `saola-ui` to Web or Tauri/Electron

If you started with **Path 1** or **Path 2** and later want its ready-made adaptive components (`Theme`, `Scaffold`, `Menu`, `Modal`, `NavBar`...), simply run:

```bash
cargo add saola-ui
```

Then import them with `@use saolaui::{ Theme, Scaffold, Button }` in `.sao`; `saola build` will automatically discover and bundle `saola-ui` CSS.
