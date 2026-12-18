---
title: Modules & Pages
description: Implementing SaolaModule, registering named context routes and returning SaolaPage responses.
---

# Modules & Pages

Business features in a Saola backend are organized into **modules** implementing `SaolaModule`. Each module declares its routes per context and renders pages with `SaolaPage`.

## Defining a `SaolaModule`

```rust
use laravel::http::{Request, Response};
use laravel::prelude::*;
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

pub struct Docs;

impl SaolaModule for Docs {
    fn name(&self) -> &'static str {
        "docs"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if !ctx.is("web") {
            return;
        }
        ctx.get("/docs/{slug}", show)
            .name("docs.show")
            .page("web.modules.docs.show");
    }
}
```

Register the module in `src/saola.rs`:

```rust
SaolaServiceProvider::new()
    .with_context(ContextSpec::new("web").with_target(ContextTarget::WebHydrate))
    .with_module(Docs)
```

## Route naming rules

`saola-kit` automatically namespaces route names by context (`web.docs.show`). Always assign `.name(...)` to every non-API route so views and `sao-dist` can resolve them reliably.

## Returning `SaolaPage`

```rust
async fn show(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    let page = content::load("en", &slug).or_abort(404)?;
    Ok(SaolaPage::new("web", "web.modules.docs.show", json!({ "page": page }))
        .title(format!("{} — Saola", page.title))
        .locale("en")
        .respond(&request)
        .await)
}
```

`SaolaPage::respond(&request)` inspects the incoming request headers:

- **Standard browser GET**: Renders the compiled MiniJinja template into `resources/views/_system/app.html` with `APP_CONFIGS` and `saola-ssr` boot JSON.
- **SPA / `Accept: application/json` / Native `SaolaHttp`**: Returns a compact JSON envelope containing `view`, `data`, `title`, `locale`, `site`, `i18n`, and `auth` metadata.

### Next steps

Understand how SSR rendering and hydration connect in [SSR & Hydration](ssr).
