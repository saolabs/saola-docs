---
title: Modules & Pages
description: Complete guide to implementing SaolaModule, registering context-scoped routes in src/saola.rs, and returning SaolaPage for SSR and SPA/Native.
---

# Modules & Pages

Each backend feature in Saola is organized as a **module** implementing `SaolaModule`, which registers context-scoped routes and returns typed `SaolaPage` responses.

## 1. Define a `SaolaModule`

Create `src/modules/todos/mod.rs`:

```rust
use laravel::http::{Request, Response};
use laravel::prelude::*;
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

pub struct Todos;

impl SaolaModule for Todos {
    fn name(&self) -> &'static str {
        "todos"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/todos", index)
                .name("todos.index")
                .page("web.modules.todos.index");

            ctx.get("/todos/{id}", show)
                .name("todos.show")
                .page("web.modules.todos.show");
        }
    }
}
```

## 2. Register contexts & modules in `src/saola.rs`

```rust
use saola_kit::SaolaServiceProvider;
use saola_kit::context::{ContextSpec, ContextTarget};

pub fn provider() -> SaolaServiceProvider {
    SaolaServiceProvider::new()
        .with_context(ContextSpec::new("web").with_target(ContextTarget::WebHydrate))
        .with_context(ContextSpec::new("api").with_prefix("/api").with_target(ContextTarget::Api))
        .with_module(crate::modules::home::Home)
        .with_module(crate::modules::todos::Todos)
}
```

- `ContextTarget::WebHydrate`: Server-renders MiniJinja HTML on first load, then hydrates into a browser SPA.
- `ContextTarget::Api`: JSON routes with no session and no pages.
- Every route outside `api` **must** call `.name(...)`; `saola-kit` prefixes the context automatically (e.g. `web.todos.index`).
- `.page(...)` comes after `.name(...)`. It tells the client which view the route opens. `.client_middleware("auth")` after it runs your [client middleware](client-overview) of that name before the page opens, for example to send guests to the login page. The server still has to check.
- A second context with the same screen, such as `app`, needs its own prefix and its own view name: `web.modules.home.index` and `app.modules.home.index` in the `src/saola.rs` that `saola install` writes show the pattern.

### Give every page a value

`with_share` sends one value along with every page of the website:

```rust
SaolaServiceProvider::new()
    .with_share("company.phone", |_request| Ok(Some(json!("1900 1234"))))
```

Read it in a function: `App.shared('company.phone', '')`. A template cannot call it.

- Return `Ok(None)` to leave the value out for this request.
- The browser reads these values when the page loads, not at each screen change. SwiftUI and Compose apps do not receive them.
- Every visitor can see them, so never share a secret.

## 3. Build responses with `SaolaPage`

`SaolaPage::new(context, view_key, data)` provides the following builder methods:

| Method | Purpose |
|---|---|
| `.title(str)` | Page `<title>`; a `@section('meta:title', …)` in the view wins |
| `.locale(str)` | Interface locale (`en`, `vi`, ...); defaults to `SAOLA_DEFAULT_LOCALE` |
| `.site(Value)` | Public site settings exposed as `__site` in views |
| `.auth(ClientAuthProjection)` | Current user projection (`APP_CONFIGS.shared.auth`) |
| `.auth_client(AuthClientConfig)` | Standard auth transport config for `App.Auth.client` |
| `.auth_state(AuthState)` | Sets both `.auth(...)` and `.auth_client(...)` at once |
| `.revision(str)` | Revision of the compiled views; the client reloads when `X-Saola-View-Revision` changes |
| `.respond(&request)` | Finalizes and returns the appropriate `Response` |

Example handler:

```rust
async fn show(Params(id): Params<Uuid>, request: Request) -> laravel::Result<Response> {
    let todo = find_todo(id).await.or_abort(404)?;

    Ok(SaolaPage::new(
        "web",
        "web.modules.todos.show",
        json!({
            "todo": todo,
            "seo": {
                "canonical": format!("https://example.com/todos/{id}")
            }
        }),
    )
    .title(format!("{} — Saola", todo.title))
    .locale("en")
    .respond(&request)
    .await)
}
```

## 4. Automatic SSR vs JSON Envelope detection

When `.respond(&request).await` runs:
- **Direct browser GET**: If a compiled MiniJinja template exists under `resources/views/`, the server renders full HTML inside `resources/views/_system/app.html` with `window.APP_CONFIGS` and `<script data-ref="saola-ssr">`. Without a compiled template it sends the empty shell and the client draws the page.
- **SPA navigation / Native `SaolaHttp`** (requests carrying `X-Saola-Client`, `X-Sao-Response: json` or `Accept: application/json`): Returns a compact JSON envelope `{ data, view, auth, locale, site }` (with `X-Saola-Envelope: 1`), skipping full HTML rendering. `site` is there only when you call `.site(...)`.
