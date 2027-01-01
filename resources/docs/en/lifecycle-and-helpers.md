---
title: Lifecycle & Helpers
description: View lifecycle hooks (mounted, unmounted), template helper functions (trans, href, count) and script rules.
---

# Lifecycle & Helpers

Saola provides a small, cross-platform set of lifecycle hooks for `<script setup>` and built-in template helpers that compile consistently across MiniJinja, browser JavaScript, SwiftUI, and Jetpack Compose.

## Script lifecycle hooks

Declare functions named `mounted` and `unmounted` inside `<script setup lang="ts">` for side effects that should run only after a screen mounts on a client target:

```sao
@state seconds: number = 0
@state running: boolean = false

<script setup lang="ts">
async function mounted(): Promise<void> {
    setRunning(true)
    while (running) {
        await App.Native.sleep(1000)
        if (running) setSeconds(seconds + 1)
    }
}

function unmounted(): void {
    setRunning(false)
}
</script>

<template>
    <p>Elapsed: {{ seconds }}s</p>
</template>
```

> **SSR safety**: Lifecycle hooks and `<script setup>` functions never execute during server-side MiniJinja rendering. Keep initial SSR markup dependent only on `@props`, `@state` initializers, and `@computed` expressions.

`App.Native.sleep(ms)` waits on every platform. `setInterval` belongs to the browser, so `saola check` refuses it in shared code.

### Leaving a page and coming back (web)

The web client keeps the pages a reader leaves (up to ten, for ten minutes), so going back is instant. A page therefore runs more hooks there than on a phone:

| Hook | Runs when | Where |
|---|---|---|
| `mounted()` | The screen appears for the first time | Web, iOS, macOS, Android |
| `paused()`, `resumed()` | The reader leaves the page, then returns to it | Web only |
| `unmounted()` | The screen goes away for good. On the web, that is when the kept page is dropped | Web, iOS, macOS, Android |

Work that must stop as soon as the reader leaves, such as a timer or a video, should stop in `paused()` too. `@cache(false)` at the top of the file makes the client drop the page right away.

## Built-in template helpers

| Helper | Where it works | Purpose |
|---|---|---|
| `trans(key)`, `text(key)` | SSR, Web, Native | Look up a localized string from `lang/<locale>/<context>.json` |
| `href(name, params?)` | SSR, Web, Native | Resolve a named route to a URL or relative path |
| `count(arr)` | SSR, Web, Native | Return the length of an array safely (`count(page.toc) > 0`) |

## Global context variables

| Variable | Contents |
|---|---|
| `__site` | Active site settings (`locale`, `rp` route prefix, `url`) passed by `SaolaPage::site()` |
| `__layout__` | Layout prefix of the current context (`web.layouts.`) for `@extends(__layout__ + 'site')` |
| `__component__` | Component prefix (`web.components.`) for `@use __component__ + 'card' as Card` |
| `__module__` | Module prefix (`web.modules.`), for `@use __module__ + 'todos.row' as TodoRow` |

## Step-by-step: handling form input safely across Web & Native

1. Declare state at the top of the file:
   ```sao
   @state email: string = ''
   @state agreed: boolean = false
   ```
2. Bind each input to its state with `@bind(...)`:
   ```sao
   <input type="email" @bind(email)>
   <input type="checkbox" @bind(agreed)>
   ```
   To change the value on the way in, write both halves yourself:
   ```sao
   <input type="email" value="{{ email }}" @input(setEmail(event.target.value.trim()))>
   <input type="checkbox" :checked="agreed" @change(setAgreed(event.target.checked))>
   ```
   The events of a saola-ui component hand you the value itself: `<TextField :value="email" @input(setEmail($event)) />`.
3. Never read DOM elements via `document.getElementById(...)`: there is no DOM on SwiftUI and Jetpack Compose. Read from `@state`. For a long form, `new FormData(event.currentTarget)` inside an `@submit` handler works on the web, iOS, macOS and Android with `saola-compiler` 0.0.18 and `saola-native` 0.4.8 or newer.
