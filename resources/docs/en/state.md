---
title: State & Storage Tiers
description: Component reactivity (@state, @computed), shared RAM store (App.Store), persistent storage (App.Storage), OS keychain secrets, and event bus.
---

# State & Storage Tiers

Saola strictly separates local view reactivity, in-memory shared state, persistent preferences, and security secrets across Web, SwiftUI, and Jetpack Compose.

| Tier | API | Lifetime & TTL | Backing storage | Auto re-renders UI? |
|---|---|---|---|---|
| View local | `@state`, `@computed` | Single view mount | Component instance | Yes |
| Session RAM | `App.Store` | App session (`TTL` in **minutes**) | Memory + reactive signal | Yes (`SaolaAppState` / Web signals) |
| Persistent | `App.Storage` | Across app restarts on iOS and Android (`TTL` in **seconds**); see §3 for the web | `UserDefaults` / `SharedPreferences` | On explicit listener (`on`) |
| Secrets | `App.Auth` (`SaolaAuth.store`) | Until logout / rotation | Keychain / Android Keystore AES-GCM / Tauri SafeStorage | Yes (`authRevision` / `@useAuth`) |

## 1. Local reactivity (`@state` and `@computed`)

Declare local reactive variables at the top of a `.sao` file:

```sao
@prop initial: number = 0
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

`App.Store` holds shared reactive state in RAM with lazy expiration (`TTL` in **minutes**) and batched subscriptions:

```ts
// Write with optional TTL (minutes)
App.Store.set('cart.count', 3, 60)

// Read; a missing or expired key gives null
const count = App.Store.get('cart.count') ?? 0

// Subscribe to key changes (batched per tick)
const stop = App.Store.subscribe('cart.count', (next) => {
    setBadgeCount(next)
})
```

On SwiftUI and Jetpack Compose, views reading `App.Store` automatically observe `storeRevision` / Compose Snapshot state and re-render whenever keys update — no manual callbacks required inside templates.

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

In the releases after `@saolabs/client` 1.21.0, `App.Storage` keeps its values in `localStorage`, and tabs of the same site share them. When the browser blocks site data, values last until the page is closed and `set()` returns `false`.

Up to 1.21.0, `App.Storage` in the browser is the same in-memory store as `App.Store`: its values are gone after a reload. On those versions, use the `StorageService` the client exports, in a module of your own. It is the store `App.Storage` uses after the upgrade, so nothing is lost when you switch:

```ts
// resources/saola/app/prefs.ts
import { StorageService } from '@saolabs/client'

const storage = StorageService.instance()

export function saveTheme(theme: string): void {
    storage.set('prefs.theme', theme)
}

export function savedTheme(): string {
    return storage.get('prefs.theme', 'light') ?? 'light'
}
```

If the app also ships to iOS or Android, put a version with the same functions that calls `App.Storage` in `prefs.native.ts` beside it: native builds pick that file on their own. In `StorageService` too, the TTL is in seconds. `export()` returns the content as JSON and `import(json)` restores it.

## 4. OS secure token storage (`SaolaAuth.store`)

Access and refresh tokens are **never** stored in `App.Storage`, `localStorage`, `UserDefaults`, or SSR HTML:

- **Web SSR**: HttpOnly session cookie, never readable by scripts.
- **Tauri / Electron**: `KeychainTokenStorage` via Rust commands (`secure_get`, `secure_set`, `secure_delete` restricted to `saola.*` keys).
- **iOS / macOS (`SaolaNative`)**: Security Keychain (`AfterFirstUnlockThisDeviceOnly`).
- **Android (`SaolaNative`)**: Android Keystore AES-GCM encrypted storage.

## 5. Event bus (`App.Event`)

Publish decoupled cross-module events within the running client:

```ts
const off = App.Event.on('todos:updated', () => refreshList())
App.Event.emit('todos:updated')
off()   // stop listening
```

> Up to `@saolabs/client` 1.21.0 and `@saolabs/builder` 1.19.0, `saola check` knows this service as `App.Events`, a name that does not exist when the page runs. Keep `App.Event`, put `// @ts-expect-error` on the line above, and remove that comment after upgrading both.
