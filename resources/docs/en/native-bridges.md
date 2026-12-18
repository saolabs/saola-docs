---
title: Native Bridges, SaolaValue & CSS Rules
description: Extending native SwiftUI/Compose targets safely using .native.ts, .native.sao, declare function Swift/Kotlin bridges, data-native-*, and native CSS rules.
---

# Native Bridges, `SaolaValue` & CSS Rules

When compiling `.sao` files directly into SwiftUI, Jetpack Compose, and native Desktop Rust, UI rendering behaves identically without a WebView. This page documents how native bridges, dynamic data types, and native-safe CSS constraints work.

## 1. Platform-specific overrides without changing web behavior

| Mechanism | Purpose | Rule |
|---|---|---|
| `<name>.native.ts` + `<name>.ts` | Swap browser-only DOM/npm modules for native-compatible TypeScript stubs/implementations | Keep exported function signatures identical |
| `<name>.native.sao` + `<name>.sao` | Replace complex HTML/SVG fragments (such as syntax-highlighted DOM vs plain native `<pre>`) | Use for focused **components**, never duplicate root `layouts/` (`Scaffold` adapts automatically) |
| `data-native-*` attributes | Hint native behavior inside shared views without affecting Web DOM | Safe inline annotation |
| `declare function` + `*.native.swift` / `*.native.kt` | Call custom iOS/Android hardware or system APIs directly from `<script setup>` | Compiler binds generated views to your Swift/Kotlin symbols |

### Example: paired `native.sao` component

```text
views/components/
├── code-block.sao          # Web: line-by-line syntax highlighted HTML spans
└── code-block.native.sao   # Native: clean monospaced <pre>{{ text }}</pre>
```

The compiler selects `code-block.native.sao` automatically during `native-build` while Web builds continue using `code-block.sao`.

## 2. `SaolaValue` (dynamic values in Swift & Kotlin)

Because JSON envelopes and `.sao` props are dynamically shaped (`Record<string, any>`), `SaolaNative` maps dynamic values to `SaolaValue`:

- **Swift**: `@dynamicMemberLookup enum SaolaValue` (supports dot access like `page.title`, `seo.alternates`, preserves JS object key order, helpers `saolaText(...)`, `saolaTruthy(...)`, `saolaRows(...)`).
- **Kotlin**: `sealed class SaolaValue` (`orderedKeys()`, Compose Snapshot integration via `SaolaAppState`).

## 3. Native-safe CSS checklist

`rust-saoc` compiles CSS subsets directly into SwiftUI modifiers, Compose `Modifier`, and Rust layout styles. Follow these rules so both Web and Native render cleanly without warnings:

- **No `linear-gradient(...)` or `backdrop-filter`** — use flat solid surface colors.
- **No `flex-wrap: wrap`** — use `display: flex; flex-direction: row|column` or explicit responsive grids.
- **Responsive CSS grids** — always specify `grid-template-columns: repeat(N, minmax(0, 1fr))` per `@media` breakpoint.
- **Uniform borders with `border-radius`** — only mix non-uniform borders (`border-top`, `border-left`) when `border-radius` is `0`.
- **No cross-component descendant selectors** — style classes directly on elements inside each `.sao` file.
- **Links & text** — inline `<a href="...">` inside text paragraphs renders cleanly as clickable `saolaLinkText` (opening out-of-context or external URLs in the OS browser).

## 4. Inspecting native compiler warnings directly

Dump compiler diagnostics without waiting for full Xcode or Gradle compilation:

```sh
rust-saoc native-build resources/saola/web/views \
  --out=/tmp/saola-gen \
  --runtime=storage/saola/dist-runtime.json \
  --context=web \
  --emit=swiftui \
  --css-dir=resources/saola/web/assets/css \
  --ui-lib=saolaui=../saola-ui/resources 2> native.log
```

Fix any `UNSUPPORTED` lines or layout/CSS warnings at the compiler, runtime (`saola-native`), or `.sao`/CSS source — **never** edit files inside `platforms/*/generated/`.

### Next steps

Prepare debug and store builds across all platforms in [Build & Release](build-release) and [Production Deployment & CI/CD](deployment).
