---
title: SSR Hydration & Marker Contract
description: How server-rendered MiniJinja HTML connects seamlessly to @saolabs/client via deterministic comment markers and layout chains.
---

# SSR Hydration & Marker Contract

Saola avoids double work on initial load: the Rust server renders full HTML with deterministic markers and scoped IDs, and `@saolabs/client` **claims those existing DOM nodes** in place before switching to CSR updates.

## 1. The marker comment contract

Server templates and client code share one canonical comment format defined in `MarkerRegistry`:

```html
<!--s:{type}:{id}-s--> ...DOM nodes... <!--s:{type}:{id}-e-->
```

- `s` is the Saola marker prefix.
- `{id}` is `{viewId}-{hash}` (except `view`, which uses `{viewId}` directly).
- The compiler generates identical deterministic node hashes in both SSR templates and JS view code.

| Type | Shortcut | Element / Role |
|---|---|---|
| `view` | `v` | Root boundary wrapper of a view |
| `reactive` | `r` | Reactive control block (`@if`, `@foreach`, `@switch`) |
| `output` | `o` | Text or raw expression output (`{{ ... }}`) |
| `block` | `b` | Child view `@block('name')` region |
| `blockoutlet` | `bo` | Parent layout `@useBlock('name')` slot |
| `fragment` | `frg` | Grouped fragment node |
| `component` | `c` | Included component boundary (`<MyCard />`) |
| `yield` | `y` | Yield outlet |
| `foreach` / `forelse` / `each` | `fe` / `fls` / `ea` | Loop iteration markers |

## 2. How each element claims SSR DOM

When `ViewManager` runs in `initMode: 'hydrate'`, constructors claim existing nodes instead of calling `document.createElement`:

| Element type | How it claims existing DOM |
|---|---|
| `Html` element | Matches class `{viewId}-{hash}` inside `parentElement.element` (falls back to partial creation if missing) |
| `Output` | Scans `s:o:{id}-s` / `-e` comments inside parent and claims the text node in between |
| `Reactive` | Scans `s:r:{id}-s` / `-e` comments; `_hydrateChildren()` runs child factories in hydrate mode without re-inserting nodes |
| `Wrapper` | Scans `s:v:{viewId}-s` / `-e` comments |
| `BlockOutlet` | Scans `s:bo:{id}-s` / `-e` comments using a fresh `TreeWalker` |

> During hydration, `render()` builds the JS object tree and attaches listeners without calling `appendChild` or `insertBefore`. Once complete, `initMode` flips to `'create'` so subsequent reactive updates use normal CSR patching.

## 3. Exact 5-step hydration lifecycle

Because `@if` and `#foreach` branches depend on state values, state **must** be committed before rendering the hydrate tree:

```text
1. commitData()                             // Restore props/state matching SSR output
2. states.__.flushNow()                     // Discard pending flushes before subscribing
3. mainElement.render() + hydrateElementList() // Claim DOM markers & bind events in place
4. ctrl.initMode = 'create'                 // Switch future updates to CSR patching
5. start() → flushReactiveUpdatesNow() → active()
```

## 4. Layout chain hydration (`@extends` + `@block`)

When a page extends a layout (`@extends(__layout__ + 'site')`), the server renders the layout wrapper containing `BlockOutlet` markers (`s:bo:...`) and fills them with the child page's block content:

1. `ViewManager.discoverChainViewId(mountRoot, excludeIds)` discovers the layout's server `viewId` from the container's `<!--s:v:{id}-s-->` comment before rendering the layout.
2. `commitData()` runs for both layout and page.
3. Layout claims outer HTML and `BlockOutlet` markers.
4. `BlockManager.mountAllHydrate()` matches blocks by name and hydrates child factories directly inside each `BlockOutlet` marker pair without clearing DOM.
5. `start()` runs bottom-up across layout, blocks, and page.

## 5. Server boot metadata (`data-ref="saola-ssr"`)

At the end of an SSR response, the system shell (`resources/views/_system/app.html` via `saola_ssr_boot_json`) embeds one JSON metadata tag:

```html
<div id="app-root" data-server-rendered="true"><!-- ...SSR HTML... --></div>
<script type="application/json" data-ref="saola-ssr">
  {"container":"#app-root","view":"web.modules.home.index","viewId":"r8d25082d"}
</script>
```

The client reads this JSON once on boot, hydrates `#app-root` cleanly, and intercepts internal `<a href>` clicks from then on as instant SPA transitions.

### Next steps

Read about SPA route transitions in [Router](router) or backend SSR configuration in [SSR & Hydration (Backend)](ssr).
