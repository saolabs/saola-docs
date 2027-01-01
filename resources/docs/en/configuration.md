---
title: Configure and build
description: Contexts, apps, targets, engines and presentation modes; scaffold the file by CLI and verify with saola config:show.
---

# Configure and build

One `sao.config.json` drives every platform. It separates **contexts** (UI code, assets, routes, translations) from **apps** (bundle identifiers, the context each target uses, engine, output folders).

## From a new project to a running web build

After [installing](installation) `saola-kit`, run these in order. You need the database your `.env` points to (the Laravel skeleton uses PostgreSQL); run `cargo run -- migrate` before `serve`.

```bash
saola install
```

```bash
saola config:init --preset default --name "Notes" --id com.example.notes
```

```bash
saola config:show
```

`saola config:show` prints the resolved configuration:

```text
TARGET        CONTEXT  ENGINE  ID                 PLATFORM_DIR     OUT_DIR      AUTH    SERVER
main:web      web      ssr     com.example.notes  platforms/web    build        cookie  -
main:desktop  app      tauri   com.example.notes  platforms/tauri  build/tauri  bearer  http://127.0.0.1:8000
main:mobile   app      tauri   com.example.notes  platforms/tauri  build/tauri  bearer  http://127.0.0.1:8000
```

The SERVER column is the address each app calls. `saola config:show --release` shows the one a release uses.

```bash
saola add web
```

```bash
npm run dev
```

`npm run dev` serves the app and compiles `.sao` files as you save them. `saola build web` makes the production build in `public/build`.

> A project created with `saola-kit` older than 0.9 keeps its scripts and styles in `public/saola/web`. It still builds that way; run `saola build web` after each change there.

## Pick a preset

`saola config:init` writes `apps` and `defaults` in one of six shapes:

| `--preset` | Result |
|---|---|
| `default` | SSR web uses the `web` context; desktop and mobile share the `app` context with Tauri |
| `unified` | Every platform uses the `web` context |
| `split-mobile` | Desktop uses `app`, mobile uses `mobile` |
| `per-platform` | Desktop, iOS and Android each have a context |
| `native` | Native UI: SwiftUI (macOS, iOS) and Compose (Android). Windows and Linux get the early [`native` engine](desktop) |
| `multi-app` | Two apps, `user` and `admin`, with their own bundle ids; admin web is an SPA |

Other flags: `--api-url` (API address of packaged builds), `--force` (overwrite same-named contexts), `--config` (another file), `-n` (no prompts).

## The generated file

Shortened from the `default` preset (`…` marks omissions):

```json
{
  "paths": { "resources": "resources/saola", "platforms": "platforms", "build": "build", "…": "…" },
  "defaults": {
    "apiUrl": "${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}",
    "desktop": { "engine": "tauri" },
    "mobile": { "engine": "tauri" },
    "auth": { "mode": "bearer", "endpoints": { "login": "/api/auth/token", "…": "…" } }
  },
  "contexts": {
    "web": { "views": { "web": "web/views" }, "router": { "mode": "history" }, "…": "…" },
    "app": { "views": { "app": "app/views" }, "router": { "mode": "hash" }, "…": "…" }
  },
  "apps": {
    "main": {
      "name": "Notes",
      "id": "com.example.notes",
      "context": "app",
      "targets": { "web": "web", "desktop": true, "mobile": true }
    }
  }
}
```

You usually only edit `name`, `id` and `apiUrl`. `apiUrl` accepts `${VAR:-fallback}`. For releases, write your real server into `.env.production`, which `saola config:init` creates:

```dotenv
SAOLA_DIST_API_URL=https://api.example.com
```

`saola build --release` reads it for every target and stops when an app would call `localhost`.

`serverViews` lists the views the server renders, one entry per context. `saola compile` writes their templates to `resources/views/<context>` and their browser modules to `resources/js/saola/<context>`. Commit both folders, so the server runs without Node, and never edit them by hand.

## Add contexts, apps and targets

| To | Command |
|---|---|
| Add a context | `saola context:add admin --mode standalone --mkdir` |
| Add an app | `saola app:add admin --id com.example.admin --context admin --guard admin` |
| Change the engine of a platform | `saola app:target main ios --engine swiftui` |
| Turn a platform off | `saola app:target main desktop --disable` |

Run `saola config:show` again afterwards.

## Build other platforms

| To | Command |
|---|---|
| Install the native shell (before building apps) | `saola add native` |
| Create missing project files (never overwrites your edits) | `saola platform:init` |
| Desktop installer | `saola build main:desktop --release` |
| iOS app for the simulator (`swiftui` engine) | `saola build main:ios` |
| `.ipa` for a device (`swiftui` engine) | `saola build main:ios --device --release` |
| Android app | `saola build main:android --release` |
| Every enabled target | `saola build all --release` |
| Generate a GitHub Actions workflow that builds installers | `saola ci:init` |

Each desktop OS must be built on itself; iOS needs macOS and Xcode; Android needs a JDK and the Android SDK.

## How targets inherit

| Target | Comes from | Default engine |
|---|---|---|
| `web` | the `web` context | SSR (`{ "context": "admin", "mode": "spa" }` for a static admin panel) |
| `macos`, `windows`, `linux` | `desktop` → the app's context | `tauri` |
| `ios`, `android` | `mobile` → the app's context | `tauri` |

The default app context is `app`; it falls back to `web` only when there is no `app` context. Web SSR authenticates with a cookie, every other target with a Bearer token.

## Context presentation modes

| Mode | Layout under `resources/saola/<context>/` | Use it when |
|---|---|---|
| `standalone` | `app/`, `assets/css/app.css`, `views/` | Default: mobile, desktop, admin, single-design web |
| `theme` | adds `themes/<theme>/{app,assets,views,lang}`; chosen by config or `SAOLA_<CONTEXT>_THEME` | A few skins switched at build/deploy time |
| `admin-theme` | themes with `theme.manifest.json` | Administrators switch themes at runtime |

CSS always lives in `assets/css/app.css`; the build discovers it, no configuration needed.

```bash
saola context:add store --mode theme --theme aurora --mkdir
```

## Multiple apps

```bash
saola app:add admin --title "Acme Admin" --id com.acme.admin --context admin --guard admin
```

With two or more apps each gets its own `platforms/<app>/...`, `build/<app>/...` and **its own bundle id**. Never change a released `id`: users are signed out and updates no longer follow.

## Signing native apps

The signing keys go in `.env`; the `saola` commands add the missing lines. How to get each one: [Build & Release](build-release).

| Folder | Key file instead of `.env` (git-ignored) | Variables in `.env` or CI |
|---|---|---|
| `platforms/apple` | `Signing.xcconfig`, copied from `Signing.example.xcconfig` | `SAOLA_APPLE_TEAM_ID`, `SAOLA_SIGN_IDENTITY`, `SAOLA_IOS_PROVISION_PROFILE` |
| `platforms/android` | `keystore.properties`, copied from `keystore.properties.example` | `SAOLA_ANDROID_KEYSTORE`, `SAOLA_ANDROID_STORE_PASSWORD`, `SAOLA_ANDROID_KEY_ALIAS`, `SAOLA_ANDROID_KEY_PASSWORD` |

Never commit a key or password. Without one, `--release` still builds, unsigned, with a warning.
