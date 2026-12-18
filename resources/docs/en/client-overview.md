---
title: Web Client (@saolabs/client)
description: Architecture, ESM entry points, bootstrap lifecycle, standalone mounts, plugins, middleware guards and testing in @saolabs/client.
---

# Web Client (`@saolabs/client`)

`@saolabs/client` is Saola's lightweight TypeScript browser runtime. On server-rendered pages it claims existing HTML and attaches reactivity without rebuilding the DOM; afterwards it takes over navigation as an instant SPA, or boots standalone inside packaged `sao-dist` / Tauri / Electron shells.

## Package entry points (ESM)

`@saolabs/client` ships pure ESM bundles with three documented entry points:

| Import path | Exports |
|---|---|
| `@saolabs/client` | Core app bootstrap, `ViewManager`, `ViewController`, `Router`, `HttpService`, `BearerAuthClient`, `Store`, `Storage`, `I18n`, `Event`, `Logger` |
| `@saolabs/client/plugins` | `createPlugin`, `pluginManager` for modular runtime extensions |
| `@saolabs/client/testing` | `mount`, `mountView`, `nextFrame`, `Harness` for DOM/jsdom component testing |

> Always import with explicit extensions when referencing compiled ESM view modules, and run in a DOM or `jsdom` environment (server SSR runs in Rust MiniJinja, not Node).

## Bootstrap & runtime lifecycle

When the page loads `web.js`, the boot sequence runs:

1. **Read `APP_CONFIGS` / runtime metadata**:
   - Picks up context mode (`ssr` vs packaged `dist`), `routes`, `auth` mode (`cookie` or `bearer` + `apiUrl`), `i18n` catalogs (`scope`, `revision`, `messages`), and SSR hydration payload (`data-ref="saola-ssr"`).
2. **Initialize services on `App`**:
   - Registers `App.Router` (History API on web, Hash mode when configured for static dist), `App.Http`, `App.Auth`, `App.I18n`, `App.Store`, `App.Storage`, `App.Event`, and `App.Logger`.
   - When `auth.mode === 'bearer'`, restores tokens from `KeychainTokenStorage` (Tauri/Electron) or memory before first render.
   - When `auth.mode === 'cookie'`, activates `AuthTabSync` across tabs via `BroadcastChannel` + focus/visibility checks.
3. **Mount or hydrate entry view**:
   - On SSR HTML (`data-server-rendered="true"`): `ViewManager.hydrateView()` binds states and claims DOM markers in place.
   - On SPA shells / packaged dist: fetches initial route data (if `@await`) and mounts the compiled `View` class via `ViewManager`.

## Standalone mounts & theme sharing

You can mount compiled `.sao` components programmatically into any container (or DOM island):

```ts
import { mountView } from '@saolabs/client'
import TodoWidget from './compiled/todo-widget.js'

const handle = mountView(TodoWidget, { initial: [] }, '#widget-root')
// Later:
handle.destroy()
```

When loading external runtime themes (`admin-theme` / `theme` bundles), configure Vite to externalize `@saolabs/client` (`build.rollupOptions.external: ['@saolabs/client']`) so host app and dynamically loaded theme modules share one singleton `App` instance, router, and store.

## Client middleware & navigation guards

Forms and views can register composable guards without overwriting host `beforeEach` handlers:

```ts
<script setup lang="ts">
let removeGuard: (() => void) | null = null

function mounted(): void {
    removeGuard = App.Router.addNavigationGuard((to, from) => {
        if (hasUnsavedChanges) {
            return window.confirm('Discard unsaved edits?')
        }
        return true
    })
}

function unmounted(): void {
    removeGuard?.()
}
</script>
```

Returning `false` aborts navigation before unmounting the current screen and automatically restores the previous URL for both History and Hash routers (including browser Back/Forward actions).

## Plugins (`@saolabs/client/plugins`)

Extend runtime services cleanly via plugins:

```ts
import { HttpService } from '@saolabs/client'
import { createPlugin, pluginManager } from '@saolabs/client/plugins'

const http = new HttpService()

pluginManager
    .register(createPlugin('analytics-timeout', () => {
        http.setTimeout(5000)
    }))
    .install('analytics-timeout')
```

## Testing compiled components (`@saolabs/client/testing`)

Verify compiled `.sao` views directly in Vitest/jsdom without launching a full backend:

```ts
import { mount, nextFrame } from '@saolabs/client/testing'
import Counter from './compiled/counter.js'

const counter = mount(Counter, { initial: 3 })
counter.container.querySelector('button')?.click()
await nextFrame()
expect(counter.text()).toContain('4')
counter.destroy()
```

### Next steps

Inspect how `@saolabs/client` attaches to server-rendered HTML in [SSR Hydration & Markers](hydration) or explore [Router](router).
