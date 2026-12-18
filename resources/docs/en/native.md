---
title: Native Apps (SwiftUI & Compose)
description: How rust-saoc compiles .sao views, CSS and TypeScript directly to SwiftUI and Jetpack Compose without a WebView.
---

# Native Apps (SwiftUI & Compose)

Unlike hybrid wrappers that embed a browser engine, Saola compiles `.sao` views, CSS stylesheets, and TypeScript modules directly to **SwiftUI** (iOS & macOS) and **Jetpack Compose** (Android), backed by `saola-native` and `saola-ui`.

## Native compilation pipeline

```text
  [ view.sao + app.css + module.ts ]
                   │
                   ▼  rust-saoc native-build
     ┌─────────────┴─────────────┐
     ▼                           ▼
SwiftUI Emitter             Compose Emitter
(*.swift + SaolaUI)         (*.kt + dev.saola.ui)
     │                           │
     ▼                           ▼
SaolaNative (Swift)         saolanative (Kotlin)
- SaolaRouter / Routes      - SaolaRouter / Routes
- SaolaHttp + Keychain      - SaolaHttp + EncryptedPrefs
- jsmod TS subset runner    - SaolaPageData + i18n
```

- **No WebView**: Native layouts map HTML flex/grid boxes directly to `VStack`/`HStack`/`LazyVGrid` in SwiftUI and `Column`/`Row` in Jetpack Compose.
- **Live data sync**: Pages annotated with `@await` use `SaolaPageData` to render immediately with `@props` defaults and re-render as soon as `GET <apiUrl><route.path>` returns.
- **Never edit `platforms/*/generated/`**: Those files are regenerated on every `saola:build`. Fix issues in your `.sao`/CSS/TS sources, in `saola-compiler`, or in `saola-native`/`saola-ui`.

## Step-by-step: building your first native app

### Step 1: Configure `sao.config.json` targets

```json
{
  "apps": {
    "main": {
      "name": "Saola",
      "id": "org.saolabs.docs",
      "context": "web",
      "targets": {
        "macos": { "context": "web", "engine": "swiftui" },
        "ios": { "context": "web", "engine": "swiftui" },
        "android": { "context": "web", "engine": "compose" }
      }
    }
  }
}
```

### Step 2: Scaffold missing native platform files

```bash
cargo run -- saola:platform:init
```

This creates `platforms/apple/Info.plist`, `platforms/apple/Info.macos.plist`, `platforms/apple/SaolaNativeApp.swift`, and `platforms/android/` Gradle wrappers while preserving any manual customizations.

### Step 3: Build and run

```bash
# macOS native app (SwiftUI)
cargo run -- saola:build main:macos --no-installer

# iOS Simulator
cargo run -- saola:build main:ios

# Android APK
cargo run -- saola:build main:android
```

When developing locally against workspace checkouts of `saola-compiler` and `saola-native`:

```bash
SAOLA_COMPILER=$PWD/../.cargo-target/debug/rust-saoc \
SAOLA_NATIVE_DIR=$PWD/../saola-native \
cargo run -- saola:build main:macos --no-installer
```

## Supported HTML, CSS & Script subset

| Group | Supported directly on Native | Notes / Escape hatches |
|---|---|---|
| Layout CSS | `display: flex`, `flex-direction`, `gap`, `align-items`, `justify-content`, `flex: 1`, `display: grid` (`repeat(N, minmax(0, 1fr))`), `margin`, `padding` | Avoid `flex-wrap`, `linear-gradient`, `backdrop-filter`, `position: absolute` for main layout |
| Visual CSS | Colors, `var(--...)`, `@media (prefers-color-scheme: dark)`, `@media (max-width: ...)`, `border`, `border-radius`, typography | Use uniform borders when combining with `border-radius` |
| Tags | `div`, `section`, `header`, `footer`, `nav`, `article`, `h1`–`h3`, `p`, `span`, `a`, `button`, `form`, `input`, `textarea`, `select`, `img`, `table`, static `<svg>` | Use `saolaui::*` components for `Scaffold`, `Menu`, `NavBar`, `TopAppBar`, `IconButton` |
| Script | Top-level functions, `@state`, `@computed`, `App.Router/Http/Auth/Store/Storage/I18n` | Browser DOM (`document`, `window`) is rejected unless isolated in `.native.ts` / `.native.sao` |

## Native escape hatches (ignored by Web)

1. **`data-native-model="stateName"`**: Turns a `contenteditable` element into a two-way native multiline input bound to `@state stateName: string`.
2. **`<name>.native.ts`**: Placed beside `<name>.ts` with identical exports when a service wraps DOM or browser-only npm packages.
3. **`<name>.native.sao`**: Placed beside `<name>.sao` for isolated browser-only widgets (rich editors, PDF viewers, 3D scenes). Never duplicate layout files.

### Next steps

Prepare production packages across all targets in [Build & Release](build-release).
