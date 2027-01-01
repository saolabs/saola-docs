---
title: Router & Navigation
description: Named routes, href() resolution, History vs Hash modes, navigation guards, and cross-platform routing across @saolabs/client and SaolaNative.
---

# Router & Navigation

Saola's router acts identically across Web History API, packaged Hash mode (`saola dist` / Tauri), and native SwiftUI / Jetpack Compose navigation stacks (`SaolaRouter`). See [URL & Route Rules](url-and-routes) for why internal URLs must never be hardcoded in `.sao` views.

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

`<script setup>` calls `href` and `go` directly; a `.ts` file imports them from `@saolabs/client` first. The other methods live on `App.Router`:

```ts
function openUser(id: string): void {
    go('web.users.show', { id })
}

function replaceTab(tab: string): void {
    App.Router.replace(href('web.users.show', { id: userId, tab }))
}

function shareUrl(slug: string): string {
    return href('web.docs.show', { slug })
}
```

| Method | Web (SSR / SPA) | Dist (`hash`) | Native (SwiftUI / Compose) |
|---|---|---|---|
| `href(name, params)` | Relative path or cross-context origin | Hash-safe or full origin (`apiUrl`) | Matched route path or full URL |
| `go(name, params)` | `history.pushState` + fetch JSON envelope | Hash transition + fetch JSON | `NavigationStack` / backstack push |
| `App.Router.navigate(target)` | Same as `go`, for a path or a route name without parameters | Same | Same |
| `App.Router.replace(target)` | `history.replaceState` | Replaces hash entry | Replaces top screen in stack |
| `App.Router.back()` | `history.back()` | Pops hash history | Pops screen from native stack |
| `App.Router.current()` | `{ name, path, params, query }` of the open screen, or `null` | Same | Same |

> `navigate()` and `replace()` accept a route name (`'web.todos'`) or a path (`/users/42?tab=posts#bio`). To pass parameters, give them the result of `href()`.

In a packaged app, `go()` to a page of another context leaves the app: `href()` returns the full address on your website, which opens in the person's browser.

> Up to `@saolabs/client` 1.22.0, the types do not list `current()`, `back()` and `addNavigationGuard()`, so `saola check` reports them. On those versions, declare them once in a `.d.ts` file of your project:
>
> ```ts
> export {}
> declare module '@saolabs/client' {
>     interface RouterInterface {
>         current(): { name: string; path: string; params: Record<string, any>; query: Record<string, any> } | null
>         back(): void
>         addNavigationGuard(guard: (to: any, from: any) => boolean): () => void
>     }
> }
> ```

## Navigation guards (`beforeEach` & `addNavigationGuard`)

`App.Router.beforeEach` and `afterEach` watch every navigation of the site. For one screen, use `addNavigationGuard`: it adds a guard next to the others and returns the function that removes it.

```sao
@state dirty: boolean = false
@cache(false)

<script web setup lang="ts">
let removeGuard: (() => void) | null = null

function mounted(): void {
    removeGuard = App.Router.addNavigationGuard(() => {
        return !dirty || window.confirm('Leave with unsaved changes?')
    })
}

function unmounted(): void {
    removeGuard?.()
}
</script>
```

`@cache(false)` lets go of the page as soon as the reader leaves, so its guard goes too. Without it the page stays in memory and keeps asking.

Guards exist in the web client only, which is why the script says `web`. If the desktop app uses Tauri, write `<script setup="web,macos,windows,linux">`. On iOS and Android, save a draft instead.

If any guard returns `false`, navigation is aborted before leaving the view, and the URL is restored automatically (for both History and Hash modes, even on browser Back).

## External & full-reload links

Add `data-nav="false"` on links that should bypass SPA interception (full browser reloads, file downloads, or external websites):

```sao
<a data-nav="false" href="https://github.com/saolabs" rel="noopener">GitHub</a>
```

On native SwiftUI/Compose apps, and in Tauri apps with `saola-tauri` 0.2, external `https://` links and out-of-context internal links open in the person's browser.
