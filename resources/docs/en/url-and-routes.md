---
title: URL & Route Rules
description: Mandatory contract forbidding hardcoded URLs in views, enforcing context route names, and resolving cross-origin dist/native URLs.
---

# URL & Route Rules

URL prefixes, localized slugs, domains, and packaged API origins are **routing concerns**, never view concerns. Following Saola's URL contract lets you deploy the exact same `.sao` files on SSR, subdirectories, subdomains, hash-routed Tauri bundles, and native mobile binaries.

## 1. The three non-negotiable rules

1. **Never hardcode internal URLs inside `.sao` views or view scripts.**
   Every `<a href>`, `<form action>`, programmatic navigation, and API request must resolve through `href(name, params)` or `go(name, params)`:

   ```sao
   {{-- Wrong --}}
   <a href="/todos">Todos</a>
   <button @click(App.Http.get('/api/todos'))>Load</button>

   {{-- Right --}}
   <a href="{{ href('web.todos.index') }}">Todos</a>
   <button @click(App.Http.get(href('api.todos.index')))>Load</button>
   ```

2. **Every route must be named (`<context>.<module>.<action>`).**
   The only permitted exception is an internal `api` route never invoked by any view. Any non-`api` route missing `.name(...)` triggers `ContextError::UnnamedRoutes` when `SaolaServiceProvider` builds its `RouteIndex`.
3. **Route names are contracts; URL strings are not.**
   Never concatenate strings like `'/api/todos/' + id`. Pass parameters so optional segments and percent-encoding are handled cleanly:

   ```ts
   href('api.todos.update', { id: todo.id })
   ```

### In scripts

A view script calls `href`, `go`, `text` and `trans` directly:

```ts
function open(id: string): void {
    go('web.todos.show', { id })
}
```

There is nothing to import in a `.sao` file; a `.ts` module writes `import { href, go } from '@saolabs/client'`. `App.Router.href(...)` and `App.Router.go(...)` do the same; they are the only spelling before `saola-compiler` 0.0.22 and `@saolabs/client` 1.21.0.

### Intentional exceptions (`sao-allow-url`)

If a template intentionally requires a fixed hardcoded path, append `sao-allow-url` on that exact line and document the reason in code review:

```html
<a href="/legacy-callback" sao-allow-url>Legacy callback</a>
```

## 2. How `href()` resolves across environments

| Scenario | Resolved output |
|---|---|
| Web SSR / dev, same context | Relative path (`/todos`) |
| Web SSR / dev, other context or subdomain | Full domain URL configured on the target `ContextSpec` |
| Packaged `dist` / native, same context | Relative path (handled by history/hash or `SaolaRouter`) |
| Packaged `dist` / native, `api` or other context | Full origin URL (`productionUrl` / `apiUrl` + path) |
| Any target with `href(name, params, { absolute: true })` | Full URL with origin |

In a packaged app, a link to another context opens the full address on your website in the person's browser, because the app contains only its own context.

## 3. Configuring origins without editing views

Configure `productionUrl` and `apiUrl` in `sao.config.json` or environment variables:

```json
{
  "dist": {
    "productionUrl": "https://app.example.com",
    "apiUrl": "https://api.example.com"
  },
  "contexts": {
    "admin": {
      "dist": { "productionUrl": "https://admin.example.com" }
    }
  }
}
```

`dist` holds the values for every context; `contexts.<name>.dist` replaces them for one. The same settings come from the environment, read from `.env`, `.env.production` and the shell, in that order:

- `SAOLA_DIST_API_URL`: origin prepended to `href('api.*')` in packaged builds and native apps.
- `SAOLA_DIST_PRODUCTION_URL` / `SAOLA_DIST_<CONTEXT>_PRODUCTION_URL`: SPA origin for cross-context links (links into a hash-routed SPA automatically format as `https://.../#/path`).

## 4. Automated lint & enforcement

- **Route table guard (`saola-kit`)**: throws `ContextError::UnnamedRoutes` at route-index build time if a non-`api` route lacks a name.
- **View URL linter (`saola dist`)**: checks every `.sao` file before bundling. Any literal `href="/..."`, `action="/..."`, `navigate('/...')`, or `location.href = '/...'` fails the build with the exact file and line number.
