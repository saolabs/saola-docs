---
title: Native Apps (SwiftUI & Compose)
description: How rust-saoc compiles .sao views, CSS and TypeScript directly to SwiftUI and Jetpack Compose without a WebView.
---

# Native Apps (SwiftUI & Compose)

Unlike hybrid wrappers that embed a browser engine, Saola compiles `.sao` views, CSS stylesheets, and TypeScript modules directly to **SwiftUI** (iOS & macOS) and **Jetpack Compose** (Android), backed by `saola-native` and `saola-ui`. For Windows and Linux, package the same views with Tauri: see [Desktop](desktop).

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
- SaolaHttp + Keychain      - SaolaHttp + Keystore
- jsmod TS subset runner    - SaolaPageData + i18n
```

- **No WebView**: Native layouts map HTML flex/grid boxes directly to `VStack`/`HStack`/`LazyVGrid` in SwiftUI and `Column`/`Row` in Jetpack Compose.
- **Live data sync**: Pages annotated with `@await` use `SaolaPageData` to render immediately with `@props` defaults and re-render as soon as `GET <apiUrl><route.path>` returns.
- **Never edit `platforms/*/generated/`**: Those files are regenerated on every `saola build`. Fix issues in your `.sao`/CSS/TS sources, in `saola-compiler`, or in `saola-native`/`saola-ui`.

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
saola platform:init
```

This creates `platforms/apple/Info.plist`, `platforms/apple/Info.macos.plist`, `platforms/apple/SaolaNativeApp.swift`, and `platforms/android/` Gradle wrappers while preserving any manual customizations.

### Step 3: Build and run

```bash
# macOS native app (SwiftUI)
saola build main:macos --no-installer

# iOS Simulator
saola build main:ios

# Android APK
saola build main:android

# Only generate the code and print the compiler warnings
saola build main:ios --codegen-only
```

When developing locally against workspace checkouts of `saola-compiler` and `saola-native`:

```bash
SAOLA_COMPILER=$PWD/../.cargo-target/debug/rust-saoc \
SAOLA_NATIVE_DIR=$PWD/../saola-native \
saola build main:macos --no-installer
```

## Supported HTML, CSS & Script subset

| Group | Supported directly on Native | Notes / Escape hatches |
|---|---|---|
| Layout CSS | `display: flex`, `flex-direction`, `gap`, `align-items`, `justify-content`, `flex: 1`, `display: grid` (`repeat(N, minmax(0, 1fr))`), `margin`, `padding` | Avoid `flex-wrap`, `linear-gradient` and `backdrop-filter`. `position` has its own rules: see [Native bridges](native-bridges) |
| Visual CSS | Colors, `var(--...)`, `@media (prefers-color-scheme: dark)`, `@media (max-width: ...)`, `border`, `border-radius`, typography | Use uniform borders when combining with `border-radius` |
| Tags | `div`, `section`, `header`, `footer`, `nav`, `article`, `h1`–`h3`, `p`, `span`, `a`, `button`, `form`, `input`, `textarea`, `select`, `label`, `img`, `table`, `details`, `pre`, static `<svg>` | Use `saolaui::*` components for `Scaffold`, `Menu`, `NavBar`, `TopAppBar`, `IconButton`. `iframe`, `video`, `audio`, `canvas` and `dialog` are not drawn; `saolaui::WebView` shows a web page |
| Script | Functions, constants, arrow functions and classes, imports of your own `.ts` files, `@state`, `@computed`, `App.Router/Http/Auth/Store/Storage/Helper/Native` | DOM calls (`document`, `window`) do nothing and give a warning; `Intl` fails when it runs. Put such code in a `.native.ts` / `.native.sao` pair. Module translation needs a `tsconfig.json` in the project |

## Platform-specific escape hatches

1. **Inline platform blocks inside `.sao`** (`saola-compiler` 0.0.28+): for small per-platform differences, use `<ios>…</ios>`, `@only('ios', 'android') … @endonly`, `@iosonly … @endiosonly`, `<script ios setup>`, or `<style ios>` using the six canonical names `web`, `ios`, `android`, `macos`, `linux`, `windows`.
2. **Native Liquid Glass tab bar on iOS 26+**: `SaolaRoot` (`saola-native` 0.4.16+) wraps `NavigationStack` in a persistent `UITabBarController` so `saolaui::NavBar` gets genuine system Liquid Glass transitions.
3. **`data-native-model="stateName"`**: Turns a `contenteditable` element into a two-way native multiline input bound to `@state stateName: string`.
4. **`<name>.native.ts`**: Placed beside `<name>.ts` with identical exports when a service wraps DOM or browser-only npm packages.
5. **`<name>.native.sao`**: Placed beside `<name>.sao` for isolated browser-only widgets (rich editors, PDF viewers, 3D scenes). Never duplicate layout files.
