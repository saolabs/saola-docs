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
        if ctx.is("web") || ctx.is("app") {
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
        .with_context(ContextSpec::new("app").with_target(ContextTarget::Standalone))
        .with_module(crate::modules::home::Home)
        .with_module(crate::modules::todos::Todos)
}
```

- `ContextTarget::WebHydrate`: Server-renders MiniJinja HTML on first load, then hydrates into a browser SPA.
- `ContextTarget::Standalone`: Packaged SPA / Tauri / Electron / Native.
- Every route outside `api` **must** call `.name(...)`; `saola-kit` prefixes the context automatically (e.g. `web.todos.index`).

## 3. Build responses with `SaolaPage`

`SaolaPage::new(context, view_key, data)` provides the following builder methods:

| Method | Purpose |
|---|---|
| `.title(str)` | Page `<title>` and native screen title |
| `.locale(str)` | Interface locale (`en`, `vi`, ...); defaults to `SAOLA_DEFAULT_LOCALE` |
| `.site(Value)` | Public site settings exposed as `__site` in views |
| `.auth(ClientAuthProjection)` | Current user projection (`APP_CONFIGS.shared.auth`) |
| `.auth_client(AuthClientConfig)` | Standard auth transport config for `App.Auth.client` |
| `.auth_state(AuthState)` | Sets both `.auth(...)` and `.auth_client(...)` at once |
| `.revision(str)` | Compiled view revision; client reloads when `X-Saola-View-Revision` changes |
| `.respond(&request)` | Finalizes and returns the appropriate `Response` |

Example handler:

```rust
async fn show(Params(id): Params<i64>, request: Request) -> laravel::Result<Response> {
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
- **Direct browser GET**: If a compiled MiniJinja template exists under `resources/views/`, the server renders full HTML inside `resources/views/_system/app.html` with `window.APP_CONFIGS` and `<script data-ref="saola-ssr">`.
- **SPA navigation / Native `SaolaHttp`** (requests carrying `X-Saola-Client: 2` or `Accept: application/json`): Returns a compact JSON envelope `{ data, view, auth, i18n, locale, site? }` (with `X-Saola-Envelope: 1`), skipping full HTML rendering.
