---
title: Native Bridges, SaolaValue & CSS Rules
description: Extending native SwiftUI/Compose targets safely using .native.ts, .native.sao, declare function Swift/Kotlin bridges, data-native-*, and native CSS rules.
---

# Native Bridges, `SaolaValue` & CSS Rules

On iOS, macOS and Android, `.sao` views become SwiftUI and Jetpack Compose code, without a WebView. This page covers code for one platform, the values your Swift and Kotlin receive, and the CSS that works everywhere.

## 1. Platform-specific overrides without changing web behavior

| Mechanism | Purpose | Rule |
|---|---|---|
| `<name>.native.ts` + `<name>.ts` | Swap browser-only DOM/npm modules for native-compatible TypeScript stubs/implementations | Keep exported function signatures identical |
| `<name>.native.sao` + `<name>.sao` | Replace complex HTML/SVG fragments (such as syntax-highlighted DOM vs plain native `<pre>`) | Use for focused **components**, never duplicate root `layouts/` (`Scaffold` adapts automatically) |
| `<name>.android.sao` | A screen for Android only; it replaces both files above | A second screen to keep up to date: only when the shared one cannot reach Android |
| Platform blocks: `<ios>`, `@only('ios', 'android')`, `<script ios setup>` | A few lines that differ between platforms inside one view | See the section below |
| `data-native-*` attributes | Settings only the apps read, in a shared view | See the table below |
| `@media (saola-native) { … }` | CSS for the apps only: browsers skip it | Put it after the web rules, with selectors at least as strong |
| `declare function` + `*.native.swift` / `*.native.kt` | Call custom iOS/Android hardware or system APIs directly from `<script setup>` | Compiler binds generated views to your Swift/Kotlin symbols |

### Example: paired `native.sao` component

```text
views/components/
├── code-block.sao          # Web: line-by-line syntax highlighted HTML spans
└── code-block.native.sao   # Native: clean monospaced <pre>{{ text }}</pre>
```

The compiler selects `code-block.native.sao` automatically during `native-build` while Web builds continue using `code-block.sao`.

### Attributes only the apps read

Browsers ignore them, so they change nothing on the web:

| Attribute | On iOS, macOS and Android |
|---|---|
| `data-native-model="draft"` on a `contenteditable` element | A multi-line field tied to `@state draft: string`; `data-placeholder` is its hint |
| `data-native-enter="submit"` on a multi-line field in a `<form @submit>` | Enter on a hardware keyboard sends the form, Shift+Enter starts a new line |
| `data-native-markdown` on the element around `{!! md(text) !!}` | Draws the Markdown. There `md` must return the text as it is: use a `.native.ts` pair |
| `data-native-scroll="bottom"` on a scrolling box | Stays at the last line, like a chat |
| `data-native-scroll-if="open"` | Scrolls only while the expression is true |

### Parts for one platform in the same view

Needs `saola-compiler` 0.0.28 and `@saolabs/builder` 2.2. There are six names, in any case: `web`, `ios`, `android`, `macos`, `linux`, `windows`. What names no platform is for all of them.

```sao
@only('macos', 'linux', 'windows')
@const columns: number = 3
@endonly
@only('web', 'ios', 'android')
@const columns: number = 1
@endonly

<script setup lang="ts">
// every platform
</script>

<script ios android setup lang="ts">
// iOS and Android only
</script>

<script setup="windows,linux" lang="ts">
// Windows and Linux, the same as <script windows linux setup>
</script>

<template>
    @only('ios', 'macos')
        <p>App Store</p>
    @endonly
    @androidonly
        <p>Google Play</p>
    @endandroidonly
    <web>
        <p>Pay on this page</p>
    </web>
</template>

<style ios>
    p { font-weight: 600; }
</style>
```

- **`web` is a page in a browser**, on a phone too. A packaged app is its operating system: a Tauri app on Windows is `windows`, not `web`. An iPad is `ios`.
- The parts of other platforms are removed before compiling, so two parts may use the same name, like `columns` above. There is no "else": write `@only` with the remaining names.
- Several `<script setup>` of one view are merged. A function the shared part calls must exist on every platform; `saola check` names the ones that lack it.
- `<script web setup>` may use the DOM. Never write `@only` inside `<script>`: use a separate `<script ios setup>`.
- Close with the form that opened: `</ios>`, `@endiosonly`, `@endonly`. A mistake fails every build, with its line number.
- A component cannot be called `Web`, `Ios`, `Android`, `Macos`, `Linux` or `Windows`; rename it with `as`.

## 2. `SaolaValue` (dynamic values in Swift & Kotlin)

Because JSON envelopes and `.sao` props are dynamically shaped (`Record<string, any>`), `SaolaNative` maps dynamic values to `SaolaValue`:

- **Swift**: `@dynamicMemberLookup enum SaolaValue` (supports dot access like `page.title`, `seo.alternates`, preserves JS object key order, helpers `saolaText(...)`, `saolaTruthy(...)`, `saolaRows(...)`).
- **Kotlin**: `sealed class SaolaValue` (`orderedKeys()`, Compose Snapshot integration via `SaolaAppState`).

## 3. Native-safe CSS checklist

`rust-saoc` compiles CSS directly into SwiftUI modifiers and Compose `Modifier`. Follow these rules so both Web and Native render cleanly without warnings:

- **No `linear-gradient(...)` or `backdrop-filter`** — use flat solid surface colors.
- **No `flex-wrap: wrap`** — use `display: flex; flex-direction: row|column` or explicit responsive grids.
- **Responsive CSS grids** — always specify `grid-template-columns: repeat(N, minmax(0, 1fr))` per `@media` breakpoint.
- **`position: absolute`** — works when the direct parent has a `position` and the element sets `top`, `right`, `bottom` or `left` in px. `position: fixed` covers the screen and needs an edge too. `transform: translate(...)` takes px only.
- **Scrolling** — `overflow-y: auto` scrolls on a box with `flex: 1` inside a column, or with `height: 100%`.
- **Uniform borders with `border-radius`** — only mix non-uniform borders (`border-top`, `border-left`) when `border-radius` is `0`.
- **No cross-component descendant selectors** — style classes directly on elements inside each `.sao` file.
- **No `sui-…` classes on your own tags** — that CSS exists on the web only. Use the `saola-ui` component.
- **Links & text** — inline `<a href="...">` inside text paragraphs renders cleanly as clickable `saolaLinkText` (opening out-of-context or external URLs in the OS browser).

## 4. Inspecting native compiler warnings directly

Dump compiler diagnostics without waiting for full Xcode or Gradle compilation:

```bash
saola build main:ios --codegen-only 2> native.log
```

Fix any `UNSUPPORTED` lines or layout/CSS warnings at the compiler, runtime (`saola-native`), or `.sao`/CSS source — **never** edit files inside `platforms/*/generated/`.
