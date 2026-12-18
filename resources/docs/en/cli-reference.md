---
title: CLI Reference
description: Complete reference for saola-kit Cargo commands, presets, flags, and environment variables.
---

# CLI Reference

All `saola:*` commands run from your Rust application root (where `Cargo.toml` and `sao.config.json` live) via `cargo run -- <command> [args]`.

## Configuration commands

### `saola:install`

Scaffolds `src/saola.rs`, initial contexts (`web`, `app`, `mobile`, `api`), starter `.sao` views, `resources/views/_system/app.html`, and removes the default skeleton `/` route. Existing files are never overwritten.

```bash
cargo run -- saola:install
```

### `saola:config:init`

Generates or resets `apps` and `defaults` in `sao.config.json` from a preset topology:

```bash
cargo run -- saola:config:init \
  --preset <default|native|unified|split-mobile|per-platform|multi-app> \
  [--name "App Title"] [--id com.acme.app] [--api-url URL] [--force]
```

| Preset | Contexts created | Target mapping |
|---|---|---|
| `native` | `web`, `app` | Web (SSR), macOS/iOS (SwiftUI), Android (Compose), desktop (native Rust) |
| `unified` | `web` | Web (SSR), Desktop (Tauri), Mobile (Tauri) all sharing `web` |
| `default` | `web`, `app` | Web (SSR), Desktop (`app` via Tauri), Mobile (`app` via Tauri) |
| `split-mobile` | `web`, `app`, `mobile` | Separate `mobile` context extending `app` |
| `per-platform` | `web`, `desktop`, `ios`, `android` | Dedicated context per platform |
| `multi-app` | `web`, `app`, `admin`, `admin_mobile` | Separate user and admin apps |

### `saola:context:add` & `saola:app:target`

```bash
# Add a new context with standard directories
cargo run -- saola:context:add admin --mode standalone --mkdir

# Override a target on an app
cargo run -- saola:app:target main ios --context web --engine swiftui
cargo run -- saola:app:target main android --context web --engine compose

# Print resolved app/target configuration table
cargo run -- saola:config:show
```

## Platform & build commands

| Command | Purpose |
|---|---|
| `saola:add [targets...]` | Install npm dependencies and platform shells (`web`, `native`, `electron`, `ios`, `android`) |
| `saola:platform:init` | Create missing `Info.plist`, `SaolaNativeApp.swift`, Android Gradle files, and Electron entrypoints |
| `saola:export-dist` | Export routes and cross-context URLs to `storage/saola/dist-runtime.json` |
| `saola:build [spec]` | Build `all`, `web`, `desktop`, `ios`, `android`, `macos`, `windows`, `linux`, or `<app>:<target>` |

## Useful `saola:build` flags

| Flag | Effect |
|---|---|
| `--codegen-only` | Export runtime and emit `.swift`/`.kt`/JS files without running Xcode/Gradle/Tauri |
| `--no-installer` | Build native `.app` / binary without packaging `.dmg` or `.ipa` |
| `--device` | Compile iOS for physical hardware (`iphoneos` `arm64`) instead of Simulator |
| `--release` | Enable release optimizations |
| `--skip-export` | Reuse existing `storage/saola/dist-runtime.json` |

### Next steps

Learn how to deploy web bundles in [Web](web).
