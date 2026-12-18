---
title: Router & Navigation
description: Named routes, href() resolution, History vs Hash modes, navigation guards, and cross-platform routing across @saolabs/client and SaolaNative.
---

# Router & Navigation

Saola's router acts identically across Web History API, packaged Hash mode (`sao-dist` / Tauri), and native SwiftUI / Jetpack Compose navigation stacks (`SaolaRouter`). See [URL & Route Rules](url-and-routes) for why internal URLs must never be hardcoded in `.sao` views.

## Named routes & parameters in templates

Use `href(routeName, params)` in HTML and `to` / `:params` on `saola-ui` navigation components:

```sao
<a href="{{ href('web.docs.show', { slug: 'installation' }) }}">Installation</a>
<a href="{{ href(__site.rp + 'docs.show', { slug: item.slug }) }}">{{ item.title }}</a>

<NavItem icon="book" label="Docs" to="web.docs.show" :params="{ slug: 'introduction' }" />
```

### Dynamic & optional route segments

Route patterns follow standard `{param}` and optional `{param?}` syntax:

- Required segments (`/users/{id}`) are substituted and percent-encoded cleanly.
- Optional segments (`/docs/{section?}/{slug}`) omit trailing slashes when the optional parameter is absent.
- Query strings and `#hash` fragments are preserved seamlessly on both Web and `SaolaRouter.match`.

## Programmatic navigation (`App.Router`)

Inside `<script setup>` and shared TypeScript services, navigate using `App.Router`:

```ts
function openUser(id: number): void {
    App.Router.go('web.users.show', { id })
}

function replaceTab(tab: string): void {
    App.Router.replace('web.users.show', { id: userId, tab })
}

function shareUrl(slug: string): string {
    return App.Router.href('web.docs.show', { slug })
}
```

| Method | Web (SSR / SPA) | Dist (`hash`) | Native (SwiftUI / Compose) |
|---|---|---|---|
| `App.Router.href(name, params)` | Relative path or cross-context origin | Hash-safe or full origin (`apiUrl`) | Matched route path or full URL |
| `App.Router.go(target, params)` | `history.pushState` + fetch JSON envelope | Hash transition + fetch JSON | `NavigationStack` / backstack push |
| `App.Router.replace(target, params)` | `history.replaceState` | Replaces hash entry | Replaces top screen in stack |
| `App.Router.back()` | `history.back()` | Pops hash history | Pops screen from native stack |

> Both `go()` and `replace()` accept either a route name (`'web.todos'`) or a matched path (`/users/42?tab=posts#bio`).

## Navigation guards (`beforeEach` & `addNavigationGuard`)

Register host-wide guards with `beforeEach` / `afterEach`, or scoped form/page guards using `addNavigationGuard(guard)` which returns a disposer without overwriting host hooks:

```ts
let disposeGuard: (() => void) | null = null

function mounted(): void {
    disposeGuard = App.Router.addNavigationGuard((to, from) => {
        if (dirty) {
            return window.confirm('Leave with unsaved changes?')
        }
        return true
    })
}

function unmounted(): void {
    disposeGuard?.()
}
```

If any guard returns `false`, navigation is aborted before leaving the view, and the URL is restored automatically (for both History and Hash modes, even on browser Back).

## External & full-reload links

Add `data-nav="false"` on links that should bypass SPA interception (full browser reloads, file downloads, or external websites):

```sao
<a data-nav="false" href="https://github.com/saolabs" rel="noopener">GitHub</a>
```

On native SwiftUI/Compose apps, external `https://` links and out-of-context internal links automatically open in the OS browser via `SaolaNative.openUrl`.

### Next steps

Manage local signals, RAM stores, and persistent storage in [State & Storage](state).
