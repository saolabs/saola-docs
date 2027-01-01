---
title: State & Storage Tiers
description: Component reactivity (@state, @computed), shared RAM store (App.Store), persistent storage (App.Storage), OS keychain secrets, and event bus.
---

# State & Storage Tiers

Saola strictly separates local view reactivity, in-memory shared state, persistent preferences, and security secrets across Web, SwiftUI, and Jetpack Compose.

| Tier | API | Lifetime & TTL | Backing storage | Auto re-renders UI? |
|---|---|---|---|---|
| View local | `@state`, `@computed` | Single view mount | Component instance | Yes |
| Session RAM | `App.Store` | App session (`TTL` in **minutes**) | Memory | On iOS and Android; on the web through `subscribe` |
| Persistent | `App.Storage` | Across app restarts on iOS and Android (`TTL` in **seconds**); see §3 for the web | `UserDefaults` / `SharedPreferences` | No |
| Secrets | `App.Auth` (`SaolaAuth.store`) | Until logout / rotation | Keychain / Android Keystore AES-GCM / Electron `safeStorage` | Yes (`authRevision` / `@useAuth`) |

## 1. Local reactivity (`@state` and `@computed`)

Declare local reactive variables at the top of a `.sao` file:

```sao
@props { initial: number = 0 }
@state count: number = initial
@computed doubled: number = count * 2

<template>
    <button @click(setCount(count + 1))>
        {{ count }} × 2 = {{ doubled }}
    </button>
</template>
```

- `@state name: Type = value` generates `setName(nextValue)` (`setCount`, `setDrawerOpen`).
- `@computed` derives values from props and state automatically without manual effect wiring.

## 2. Shared reactive RAM store (`App.Store`)

`App.Store` keeps values that several screens share while the app runs, with an optional lifetime (`TTL` in **minutes**):

```ts
// Write with optional TTL (minutes)
App.Store.set('cart.count', 3, 60)

// Read; a missing or expired key gives null
const count = App.Store.get('cart.count') ?? 0
```

On iOS and Android, a template that reads `App.Store.get('cart.count')` redraws whenever the key changes.

A web page is first drawn by the server, which has no store, so a template there cannot read it. Copy the value into a state and follow the key:

```sao
@state cart: number = 0

<script web setup lang="ts">
let stop: (() => void) | null = null

function mounted(): void {
    setCart(App.Store.get('cart.count') ?? 0)
    stop = App.Store.subscribe('cart.count', (value: any) => setCart(value ?? 0))
}

function unmounted(): void {
    stop?.()
}
</script>
```

Writing a key several times in a row calls its subscribers once.

## 3. Persistent storage (`App.Storage`)

On iOS and Android, use `App.Storage` for user preferences, drafts, and cached settings that must survive restarts (never for auth tokens):

```ts
// Persist with optional TTL (seconds)
App.Storage.set('prefs.sidebar_collapsed', true, 86400)

const collapsed = App.Storage.get('prefs.sidebar_collapsed') ?? false
App.Storage.remove('prefs.sidebar_collapsed')
```

Expired entries are removed when they are read.

### On the web

Up to `@saolabs/client` 1.22.1, `App.Storage` in the browser is the same in-memory store as `App.Store`: its values are gone after a reload. To keep a setting there, use the `StorageService` the client exports, in a module of your own. It writes to `localStorage`, which the tabs of a site share:

```ts
// resources/saola/_common/prefs.ts
import { StorageService } from '@saolabs/client'

const storage = StorageService.instance()

export function saveTheme(theme: string): void {
    storage.set('prefs.theme', theme)
}

export function savedTheme(): string {
    return storage.get('prefs.theme', 'light') ?? 'light'
}
```

Views load it with `@import({ saveTheme, savedTheme } from '@common/prefs')`. If the app also ships to iOS or Android, put a version with the same functions that calls `App.Storage` in `prefs.native.ts` beside it: native builds pick that file on their own. In `StorageService` too, the TTL is in seconds. `export()` returns the content as JSON and `import(json)` restores it.

> Up to `saola-native` 0.4.16, iOS and Android ignore the TTL of `App.Store` and `App.Storage` in a `.ts` module, and in a script that keeps variables outside its functions. Store the time yourself there.

## 4. OS secure token storage (`SaolaAuth.store`)

Access and refresh tokens are **never** stored in `App.Storage`, `localStorage`, `UserDefaults`, or SSR HTML:

- **Web SSR**: HttpOnly session cookie, never readable by scripts.
- **Tauri**: the system keychain, through Rust commands limited to `saola.*` keys (`secure_get`, `secure_set`, `secure_delete`).
- **Electron**: a file encrypted with Electron's `safeStorage`.
- **iOS / macOS (`SaolaNative`)**: Security Keychain (`AfterFirstUnlockThisDeviceOnly`).
- **Android (`SaolaNative`)**: Android Keystore AES-GCM encrypted storage.

## 5. Event bus (`App.Event`)

Publish decoupled cross-module events within the running client:

```ts
const off = App.Event.on('todos:updated', () => refreshList())
App.Event.emit('todos:updated')
off()   // stop listening
```
