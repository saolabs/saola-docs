---
title: Production Deployment & CI/CD
description: Automated GitHub Actions release matrix (saola ci:init), multi-OS binary packaging, environment variables, and production server hardening.
---

# Production Deployment & CI/CD

Shipping a Saola product combines two workflows: deploying your Rust backend (serving SSR HTML + JSON APIs) and automating cross-OS builds for packaged desktop and mobile targets.

## 1. Automated CI/CD matrix (`saola ci:init`)

Generate a GitHub Actions release workflow covering `ubuntu-latest`, `macos-latest`, and `windows-latest` based on your `sao.config.json` targets:

```sh
saola ci:init
```

This creates `.github/workflows/saola-release.yml` (never overwriting an existing file unless `--force` is passed) with jobs wired for:

- Rust SSR + Web asset bundling (`saola build web --release`)
- Native macOS & iOS SwiftUI (`macos-latest`)
- Android Jetpack Compose (`ubuntu-latest` / JDK 21 + Android SDK)
- Desktop installers (`tauri` / `electron`) across macOS, Windows, and Linux

## 2. Production release builds

```sh
# Build all targets compatible with the current host OS in release mode
saola build all --release

# Physical iOS device build (.ipa); the variable holds the profile's name, not a file path
SAOLA_APPLE_TEAM_ID=ABCDE12345 SAOLA_IOS_PROVISION_PROFILE="My App Store Profile" \
  saola build main:ios --device --release
```

The address the apps call comes from `SAOLA_DIST_API_URL` in `.env.production`. A release that would call `localhost` stops. Check it first with `saola config:show --release`.

## 3. Deploying the Rust SSR & API server

1. **Build optimized server + web assets**:

   ```sh
   npm run build:sao -- --check   # in CI: committed views match their sources
   saola build web --release      # script and styles in public/build
   cargo build --release
   ```

   The server needs the binary, `public/`, `resources/views/` and `lang/`. It does not need Node.

2. **Configure environment variables**:

   ```dotenv
   APP_ENV=production
   APP_URL=https://app.example.com
   DATABASE_URL=postgres://user:pass@db.internal:5432/saola
   SESSION_SECURE_COOKIE=true
   ```

3. **Run behind TLS reverse proxy**: put Nginx, Caddy, or Cloudflare in front of the Rust binary, ensure `X-Forwarded-Proto` / HTTPS termination is active so `HttpOnly; Secure` session cookies apply, and keep Postgres sessions migrated (`cargo run --release -- migrate`).

## 4. Production verification checklist

- All non-`api` routes have explicit names (`<context>.<module>.<action>`).
- Zero hardcoded internal paths remain in `.sao` files (the URL linter of the app builds reports none).
- `APP_URL` on the server, and `SAOLA_DIST_API_URL` in `.env.production`, match your TLS domains.
- App bundle IDs (`com.example.myapp`) are locked before store submission because iOS Keychain / Android Keystore token namespaces depend on them.
