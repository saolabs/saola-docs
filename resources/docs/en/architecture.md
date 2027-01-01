---
title: Architecture & Cross-Platform Contract
description: How Laravel for Rust, .sao, Saola UI, @saolabs/client, and saola-native work together under one invariant behavioral contract.
---

# Architecture & Cross-Platform Contract

Saola is designed so one application codebase compiles into SEO-ready server-rendered HTML, hydrated browser SPAs, packaged desktop apps (Tauri / Electron), and true native apps (SwiftUI and Jetpack Compose) — without maintaining separate UI or routing implementations.

Rather than mechanically porting JavaScript semantics to Swift or Kotlin, every runtime implements the **same behavioral contract** using the host OS's native idioms.

## Ecosystem building blocks

| Package / Layer | Role | Targets |
|---|---|---|
| `laravel-rust` + `saola-kit` | Backend HTTP framework, `SaolaServiceProvider`, `ContextRegistry`, `ModuleRegistry`, MiniJinja SSR, `TokenStore`, CLI (`saola:*`) | Server (`x86_64` / `arm64`) & build orchestrator |
| `saola-compiler` (`rust-saoc`) | Compiles `.sao` + CSS + TypeScript into MiniJinja, browser JS, SwiftUI and Jetpack Compose | Compile time |
| `saola-ui` | One JSON spec per component, drawn by the web, SwiftUI and Compose (`Scaffold`, `Theme`, `Menu`, `NavBar`, `TopAppBar`, `Icon`, …) | Optional for Web/Tauri/Electron; used for SwiftUI and Compose |
| `@saolabs/client` | Browser SPA runtime: SSR hydration, marker claiming, reactive signals, router, `HttpService`, `BearerAuthClient` | Web SSR+SPA, Tauri, Electron |
| `saola-native` | Native Swift (`SaolaNative`) and Kotlin (`dev.saola.saolanative`) runtime: Keychain/Keystore, `SaolaRouter`, `SaolaHttp`, `SaolaAppState` | iOS, macOS, Android (True Native) |

## Layers active per delivery mode

| Delivery mode | Active layers | Not required |
|---|---|---|
| **Web only (SSR + SPA + SEO)** | `saola-kit` + `rust-saoc` + `@saolabs/client` | `saola-ui` (optional), `saola-tauri`, `saola-native` |
| **Web + Tauri / Electron** | Same as Web + `saola dist` + `saola-tauri` / `@saolabs/electron` | `saola-ui` (optional), `saola-native` |
| **Web + True Native** | All layers + `saola-ui` + `saola-native` | `saola-tauri` / Electron (unless used alongside) |

## Dual compilation pipeline

Every screen starts as `resources/saola/{context}/views/modules/<module>/<view>.sao` and bifurcates at compile time:

```text
                resources/saola/{ctx}/views/**/*.sao + app.css + *.ts
                                         │
                          rust-saoc / saola build
              ┌──────────────────────────┴──────────────────────────┐
              ▼                                                     ▼
   Web & Packaged Branch                                   True Native Branch
  ├─ MiniJinja (.jinja) ──► Server SSR HTML               ├─ SwiftUI (.swift) ──► iOS / macOS app
  ├─ ESM JS + CSS       ──► Browser Hydration / SPA       ├─ Compose (.kt)    ──► Android APK / AAB
  └─ saola dist           ──► Tauri / Electron (Bearer)     └─ Rust views (.rs) ──► Desktop binary
```

## Seven cross-platform invariants

All three UI runtimes (`@saolabs/client`, SwiftUI `SaolaNative`, and Compose `SaolaNative`) enforce seven identical rules:

1. **Boot & Restore (`Boot & Restore`)**:
   - Register the generated route table (`SaolaRoutes.register`), `apiURL`, and initial route (`SaolaGenerated.boot()` / `App.start()`).
   - `Auth.restore()` reads the token pair from OS secure storage (Keychain on Apple, Keystore on Android, SafeStorage on Tauri/Electron). If the access token is within `30s` of expiry, it rotates via `/api/auth/refresh` first; on `401` it retries once, and if refresh fails it clears tokens and returns to `guest`.
2. **Wire Protocol & Envelope**:
   - A request for a page sends `X-Sao-Response: json` and `X-Saola-Client: 2`, plus `Accept-Language` and `X-Saola-Language`.
   - The page answers with a standard envelope `{ data, view, auth, locale, site }` (flagged by `X-Saola-Envelope: 1`).
   - **Session race guard (`auth.revision`)**: each request snapshots `auth.revision` before dispatch and only runs `auth.sync(response.auth)` if it came from `apiURL` (or same-origin web) and `auth.revision` did not change mid-flight.
3. **Router & Guards**:
   - Named route resolution via `href(name, params)` (`SaolaRoutes.href`) with `{param}` and optional `{param?}` segments.
   - `go(name, params)` opens a route by name; `navigate()` and `replace()` also accept a path such as `/users/42?tab=posts#bio`.
   - `beforeEach`, `afterEach` and `addNavigationGuard` belong to the web router ([details](router)). Native apps have `href`, `go`, `navigate`, `replace`, `back` and `current`.
4. **Global Reactivity**:
   - Web uses `ReactiveDependency` (`trackDependency` signals).
   - SwiftUI injects `@ObservedObject private var __app = SaolaAppState.shared` whenever a view reads auth, i18n, or store state.
   - Jetpack Compose reads Snapshot `mutableIntStateOf` counters (`authRevision`, `localeRevision`, `storeRevision`) inside getters so UI recomposes automatically.
5. **Three-tier Storage Separation**:
   - **Secrets (`SaolaAuth.store`)**: Keychain (`AfterFirstUnlockThisDeviceOnly`) / Android Keystore AES-GCM / Tauri keychain. Never written to `localStorage`, `UserDefaults`, plain `SharedPreferences`, or SSR HTML.
   - **Persistent (`App.Storage`)**: JSON key-value store (`UserDefaults` / `SharedPreferences`) with per-key TTL in **seconds**. In the browser, up to `@saolabs/client` 1.22.0, it is in memory only ([details](state)).
   - **In-memory (`App.Store`)**: reactive session RAM store with lazy TTL in **minutes**, `onExpire` hooks, and batched `subscribe`.
6. **I18n Header Sync**:
   - Catalogs, fallback order, `:key`/`:KEY`/`:Key` single-pass interpolation, and CLDR pluralization are verified against shared golden vectors (`spec/vectors/i18n.json`).
   - Changing locale updates `Accept-Language` and `X-Saola-Language` headers immediately and triggers UI re-rendering.
7. **Lifecycle & Live Streams (SSE)**:
   - `mounted()` runs via `ViewController.mounted` (Web), `.task` (SwiftUI), and `LaunchedEffect(Unit)` (Compose).
   - `unmounted()` runs via `destroy()`, `.onDisappear`, and `DisposableEffect.onDispose`.
   - `App.Http.listen(url, fn)` reads a live stream with the same sign-in as other requests and reconnects by itself (`1s → 15s`). Native apps close it with the screen; on the web you close it ([details](services)).

## User-owned vs compiler-owned files

| Directory / File | Ownership | Safe to edit manually? |
|---|---|---|
| `resources/saola/{ctx}/views/**/*.sao`, `app/`, `assets/css/` | Your source code | Yes |
| `src/modules/**`, `src/saola.rs`, `sao.config.json` | Your backend & config | Yes |
| `platforms/apple/Info.plist`, `SaolaNativeApp.swift`, Gradle files, `tauri.conf.json` | Scaffolded once by `saola platform:init` | Yes (never overwritten without `--force`) |
| `resources/js/saola/**`, `resources/views/<context>/**`, `public/build/**`, `platforms/*/generated/**` | Compiler output (`rust-saoc`) | **No** — regenerated on every build |
