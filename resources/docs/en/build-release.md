---
title: Build & Release
description: Exporting runtime metadata, configuring environment URLs, and shipping all web, desktop and mobile targets.
---

# Build & Release

`saola-kit` and `@saolabs/builder` coordinate route export, view compilation, Vite bundling and native packaging from one `sao.config.json` manifest.

## Exporting runtime metadata (`saola export-dist`)

Packaged targets (Tauri, Electron, iOS, macOS, Android) cannot evaluate Rust route tables dynamically, so `saola export-dist` writes your context routes and app URLs to `storage/saola/dist-runtime.json`:

```bash
saola export-dist
```

`saola build` runs this step automatically unless `--skip-export` is passed.

## Environment variables for packaged builds

| Variable | Purpose |
|---|---|
| `SAOLA_DIST_API_URL` | Backend server origin baked into packaged apps (e.g. `https://api.example.com`). For releases, set it in `.env.production` |
| `SAOLA_COMPILER` | Path to a custom `rust-saoc` binary |
| `SAOLA_NATIVE_DIR` | Path to a local `saola-native` checkout for iOS/macOS/Android builds |
| `SAOLA_IOS_PROVISION_PROFILE` | **Name** of the provisioning profile (not a file path) used to sign a `--device --release` build |

## Release commands

Put the address of your server in `.env.production` (created by `saola config:init` and `saola platform:init`). `--release` builds read it for every target; a build without `--release` keeps the local address. A value set in the shell or CI wins. The file is public configuration: keep secrets out of it, and commit it if CI builds your releases. A release that would call `localhost` stops.

```dotenv
# .env.production
SAOLA_DIST_API_URL=https://api.example.com
```

```bash
# 1. Inspect resolved app targets and URLs
saola config:show --release

# 2. Build all configured targets
saola build all --release

# 3. Or build specific app targets
saola build web --release
saola build main:desktop --release
saola build main:ios --device --release
saola build main:android --release
```

## Pre-release checklist

1. Run `saola check`: syntax, web-only APIs and types of every `.sao` and `.ts` file.
2. Run `npm run build:sao -- --check`: the compiled views you committed match their sources.
3. Verify zero hardcoded internal paths in `.sao` files (the app builds reject literal internal URLs unless explicitly marked).
4. Confirm `cargo test` passes across your Rust modules and SSR integration tests.
5. For native apps, run `saola build main:ios --codegen-only` and `saola build main:android --codegen-only` and read the warnings: no view may be reported as `UNSUPPORTED`.
6. Smoke-test SSR web at both wide (`>= 900px`) and narrow (`390px`) widths, and compare against the iOS/Android native build.
