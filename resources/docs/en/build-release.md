---
title: Build & Release
description: Exporting runtime metadata, configuring environment URLs, and shipping all web, desktop and mobile targets.
---

# Build & Release

`saola-kit` and `@saolabs/builder` coordinate route export, view compilation, Vite bundling and native packaging from one `sao.config.json` manifest.

## Exporting runtime metadata (`saola:export-dist`)

Packaged targets (Tauri, Electron, iOS, macOS, Android) cannot evaluate Rust route tables dynamically, so `saola:export-dist` writes your context routes and app URLs to `storage/saola/dist-runtime.json`:

```bash
cargo run -- saola:export-dist
```

`saola:build` runs this step automatically unless `--skip-export` is passed.

## Environment variables for packaged builds

| Variable | Purpose |
|---|---|
| `SAOLA_DIST_API_URL` | Backend server origin baked into packaged apps (e.g. `https://api.example.com`) |
| `SAOLA_COMPILER` | Path to a custom `rust-saoc` binary |
| `SAOLA_NATIVE_DIR` | Path to a local `saola-native` checkout for iOS/macOS/Android builds |
| `SAOLA_IOS_PROVISION_PROFILE` | Provisioning profile used when building `--device` `.ipa` packages |

## Release commands

```bash
# 1. Inspect resolved app targets and URLs
SAOLA_DIST_API_URL=https://docs.saolabs.dev cargo run -- saola:config:show

# 2. Build all configured targets
SAOLA_DIST_API_URL=https://docs.saolabs.dev cargo run -- saola:build all --release

# 3. Or build specific app targets
cargo run -- saola:build web --release
cargo run -- saola:build main:desktop --release
cargo run -- saola:build main:ios --device --release
cargo run -- saola:build main:android --release
```

## Pre-release checklist

1. Verify zero hardcoded internal paths in `.sao` files (`sao-dist` rejects literal internal URLs unless explicitly marked).
2. Confirm `cargo test` passes across your Rust modules and `saola-docs` SSR integration tests.
3. Verify `rust-saoc native-build` reports zero unsupported views for both `--emit=swiftui` and `--emit=compose`.
4. Smoke-test SSR web at both wide (`>= 900px`) and narrow (`390px`) widths, and compare against the iOS/Android native build.
