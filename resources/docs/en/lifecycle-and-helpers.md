---
title: Lifecycle & Helpers
description: View lifecycle hooks (onMounted, onUnmounted), template helper functions (trans, href, count, value) and script rules.
---

# Lifecycle & Helpers

Saola provides a small, cross-platform set of lifecycle hooks for `<script setup>` and built-in template helpers that compile consistently across MiniJinja, browser JavaScript, SwiftUI, and Jetpack Compose.

## Script lifecycle hooks

Use `onMounted` and `onUnmounted` inside `<script setup lang="ts">` for side effects that should run only after a screen mounts on a client target:

```sao
@state seconds: number = 0

<script setup lang="ts">
let timer: number | undefined

onMounted(() => {
    timer = setInterval(() => setSeconds(seconds + 1), 1000)
})

onUnmounted(() => {
    if (timer !== undefined) clearInterval(timer)
})
</script>

<template>
    <p>Elapsed: {{ seconds }}s</p>
</template>
```

> **SSR safety**: Lifecycle hooks and `<script setup>` functions never execute during server-side MiniJinja rendering. Keep initial SSR markup dependent only on `@props`, `@state` initializers, and `@computed` expressions.

## Built-in template helpers

| Helper | Where it works | Purpose |
|---|---|---|
| `trans(key)` | SSR, Web, Native | Look up a localized string from `lang/<locale>/<context>.json` |
| `href(name, params?)` | SSR, Web, Native | Resolve a named route to a URL or relative path |
| `count(arr)` | SSR, Web, Native | Return the length of an array safely (`count(page.toc) > 0`) |
| `value(event)` | Web, Native | Extract the string value from `@input` or `@change` events |
| `checked(event)` | Web, Native | Extract boolean checked state from checkbox/switch events |

## Global context variables

| Variable | Contents |
|---|---|
| `__site` | Active site settings (`locale`, `rp` route prefix, `url`) passed by `SaolaPage::site()` |
| `__layout__` | Layout prefix (`layouts.`) for `@extends(__layout__ + 'site')` |
| `__component__` | Component prefix (`components.`) for `@use __component__ + 'card' as Card` |
| `__module__` | Current module prefix for sibling partials |

## Step-by-step: handling form input safely across Web & Native

1. Declare state at the top of the file:
   ```sao
   @state email: string = ''
   @state agreed: boolean = false
   ```
2. Bind inputs using `@bind(...)` or explicit event helpers (`value(event)` / `checked(event)`):
   ```sao
   <input type="email" value="{{ email }}" @input(setEmail(value(event)))>
   <input type="checkbox" :checked="agreed" @change(setAgreed(checked(event)))>
   ```
3. Never read DOM elements via `document.getElementById(...)` or `new FormData(form)` — both fail on SwiftUI and Jetpack Compose. Always read from `@state`.

### Next steps

Explore the cross-platform component library in [Saola UI](saola-ui).
