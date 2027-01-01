---
title: Web Client (@saolabs/client)
description: How the browser runtime starts, what it exports, middleware and guards, plugins, and testing compiled views.
---

# Web Client (`@saolabs/client`)

`@saolabs/client` is Saola's lightweight TypeScript browser runtime. On server-rendered pages it claims existing HTML and attaches reactivity without rebuilding the DOM; afterwards it takes over navigation as an instant SPA, or boots standalone inside packaged `saola dist` / Tauri / Electron shells.

## Package entry points (ESM)

`@saolabs/client` ships pure ESM bundles with three documented entry points:

| Import path | Exports |
|---|---|
| `@saolabs/client` | `App`, the short names `href`, `go`, `text`, `trans`, `defineBundle`, `authMiddleware`, `guestMiddleware`, and the classes behind `App` such as `Router`, `ViewManager`, `HttpService`, `StorageService`, `LoggerService` |
| `@saolabs/client/plugins` | `createPlugin`, `pluginManager` for modular runtime extensions |
| `@saolabs/client/testing` | `mount`, `mountView`, `nextFrame`, `visibleText` for DOM/jsdom component testing |

> The package needs a DOM: a browser, or `jsdom` in tests. The server renders with MiniJinja in Rust, not with Node.

## Bootstrap & runtime lifecycle

The entry `resources/js/web.ts` registers the compiled views and calls `App.start()`. The boot sequence then runs:

1. **Read `APP_CONFIGS` / runtime metadata**:
   - Picks up context mode (`ssr` vs packaged `dist`), `routes`, `auth` mode (`cookie` or `bearer` + `apiUrl`), `i18n` catalogs (`scope`, `revision`, `messages`), and SSR hydration payload (`data-ref="saola-ssr"`).
2. **Initialize services on `App`**:
   - Registers `App.Router` (History API on web, Hash mode when configured for static dist), `App.Http`, `App.Auth`, `App.Helper` (translations), `App.Store`, `App.Storage`, `App.Event`, and `App.Native`.
   - When `auth.mode === 'bearer'`, reads the stored tokens (the system keychain in Tauri, `safeStorage` in Electron, memory elsewhere) and asks the server who they belong to.
   - When `auth.mode === 'cookie'`, activates `AuthTabSync` across tabs via `BroadcastChannel` + focus/visibility checks.
3. **Mount or hydrate entry view**:
   - On SSR HTML (`data-server-rendered="true"`): `ViewManager.hydrateView()` binds states and claims DOM markers in place.
   - On SPA shells / packaged dist: fetches initial route data (if `@await`) and mounts the compiled `View` class via `ViewManager`.

## DOM islands & theme sharing

A rich text editor, a map or a chart library builds the elements inside its box by itself. Give it an empty element marked `data-sao-preserve-children`:

```sao
@import({ openEditor } from '@web/app/services/editor.web')

<script web setup lang="ts">
let close: (() => void) | null = null

function mounted(): void {
    close = openEditor(document.getElementById('editor'))
}

function unmounted(): void {
    close?.()
}
</script>

<template>
    <div id="editor" data-sao-preserve-children="true"></div>
</template>
```

Code that touches the DOM goes in a file named `*.web.ts`, here `editor.web.ts`; `saola check` refuses it elsewhere. Saola keeps the element's own attributes up to date and leaves everything inside it alone. The library owns that part, so close it when the view goes away.

When loading external runtime themes (`admin-theme` / `theme` bundles), configure Vite to externalize `@saolabs/client` (`build.rollupOptions.external: ['@saolabs/client']`) so host app and dynamically loaded theme modules share one singleton `App` instance, router, and store.

## Client middleware & navigation guards

Middleware runs before a page opens, and one definition serves many pages. Name it in `resources/saola/_common/bootstrap.ts` (for every context) or `resources/saola/web/app/bootstrap.ts` (for `web`):

```ts
import { authMiddleware, defineBundle, href } from '@saolabs/client'

export default defineBundle({
    name: 'app',
    middleware: {
        aliases: {
            auth: authMiddleware({ redirect: () => href('web.login') }),
            verified: ({ app }) => app.Auth.user()?.['verified'] === true || { redirect: href('web.verify') },
        },
    },
})
```

Then put the name on the route in Rust, after `.page(...)`: `.client_middleware("auth")`. `guestMiddleware` is the reverse of `authMiddleware`, for a login page.

A middleware receives `{ app, router, to, from, url, signal }` and may be `async`:

| It returns | The client |
|---|---|
| Nothing, or `true` | Opens the page |
| `false` | Stays on the current page |
| `{ redirect: address }` | Opens that page instead |

Words after a colon are passed on: `.client_middleware("role:editor")` calls `role` with `'editor'` as its second argument. Next to `aliases`, `global` lists the names that run on every page, `groups` gives one name to several, and `routes` assigns them by route name.

> Middleware saves the person a detour; it does not protect anything. iOS and Android screens do not run it and a browser can skip it, so the server must check too.

For a guard that belongs to one screen, such as a form with unsaved changes, see [Router](router).

## Plugins (`@saolabs/client/plugins`)

Extend runtime services cleanly via plugins:

```ts
import { HttpService } from '@saolabs/client'
import { createPlugin, pluginManager } from '@saolabs/client/plugins'

const http = new HttpService()

pluginManager
    .register(createPlugin('api-timeout', () => {
        http.setTimeout(5000)
    }))
    .install('api-timeout')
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
