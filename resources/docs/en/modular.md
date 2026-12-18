---
title: Modular Architecture
description: Organizing backend domains and multi-context routes into vertical SaolaModule units managed by ModuleRegistry.
---

# Modular Architecture

Saola encourages **vertical feature modules** instead of scattering controllers, routes, services, and views across disconnected folders. Each domain feature implements the `SaolaModule` trait in Rust and owns its matching `.sao` screen folder.

## Vertical module layout

A typical modular project organizes Rust logic alongside `.sao` templates by domain (`todos`, `billing`, `users`):

```text
src/
├── saola.rs                     # ContextSpec + SaolaServiceProvider + module wiring
└── modules/
    ├── mod.rs
    ├── auth/
    │   ├── mod.rs               # SaolaModule implementation
    │   ├── handlers.rs          # Web & API handlers
    │   └── tokens.rs            # TokenStore pair & refresh logic
    └── todos/
        ├── mod.rs               # SaolaModule + repository + handlers
        └── handlers.rs
resources/saola/
├── web/views/modules/
│   ├── auth/index.sao
│   └── todos/index.sao
└── admin/views/modules/
    └── todos/manage.sao
```

## The `SaolaModule` trait

`saola_kit::module::SaolaModule` mirrors Laravel's modular provider pattern inside Rust:

```rust
pub trait SaolaModule: Send + Sync + 'static {
    fn name(&self) -> &'static str;

    /// Primary UI context this module belongs to (defaults to "web").
    fn context(&self) -> &'static str { "web" }

    /// Higher priority modules register before lower priority ones.
    fn priority(&self) -> i32 { 0 }

    /// Bind repositories or singletons into Laravel's IoC Registrar.
    fn register(&self, _app: &mut Registrar) {}

    /// Register routes into any declared context (web, admin, api, subdomains).
    fn routes(&self, _ctx: &mut ContextRoutes<'_>) {}

    /// Convenience hooks for single-context web/api routes.
    fn web_routes(&self, _route: &mut Router) {}
    fn api_routes(&self, _route: &mut Router) {}
}
```

## Implementing a multi-context module

A single `TodosModule` can register public web screens, admin screens, and JSON API routes in one place:

```rust
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use laravel::container::Registrar;

pub struct TodosModule;

impl SaolaModule for TodosModule {
    fn name(&self) -> &'static str {
        "todos"
    }

    fn priority(&self) -> i32 {
        10
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton::<TodosRepo, _>(|_| TodosRepo::default());
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        // Public web SSR/SPA page
        if ctx.is("web") {
            ctx.module("todos", "/todos", |m| {
                m.get("/", handlers::index)
                    .name("index")
                    .page("web.modules.todos.index");
            });
        }

        // Internal admin surface
        if ctx.is("admin") {
            ctx.module("todos", "/todos", |m| {
                m.get("/", handlers::admin_index)
                    .name("manage")
                    .page("admin.modules.todos.manage");
            });
        }

        // Authenticated JSON API shared by Web, Desktop, and Native mobile
        if ctx.is("api") {
            ctx.module("todos", "/todos", |m| {
                m.get("/", handlers::api_list).name("index");
                m.post("/", handlers::api_store).name("store");
                m.delete("/{id}", handlers::api_delete).name("delete");
            });
        }
    }
}
```

Because route names automatically adopt the context prefix (`web.todos.index`, `admin.todos.manage`, `api.todos.store`), there are zero route collisions even when contexts share URI paths like `/todos`.

## Registering modules in `src/saola.rs`

Attach modules cleanly to `SaolaServiceProvider` (or manage a `ModuleRegistry` directly):

```rust
use saola_kit::SaolaServiceProvider;
use saola_kit::context::{ContextSpec, ContextTarget};

pub fn provider() -> SaolaServiceProvider {
    SaolaServiceProvider::new()
        .with_context(ContextSpec::new("web").with_target(ContextTarget::WebHydrate))
        .with_context(ContextSpec::new("admin").with_prefix("/admin").with_target(ContextTarget::WebHydrate))
        .with_context(ContextSpec::new("api").with_prefix("/api").with_target(ContextTarget::Api))
        .with_module(crate::modules::auth::AuthModule)
        .with_module(crate::modules::todos::TodosModule)
        .with_minijinja_helpers()
}
```

During boot, `ModuleRegistry`:
1. Sorts modules by descending `priority()` and then ascending `name()`.
2. Calls `module.register(app)` for every module so DI bindings are available before routes run.
3. Invokes `module.routes(ctx)` across all registered `ContextSpec` instances, plus `web_routes` / `api_routes` convenience hooks.

## Sharing modules across multi-app deliverables

Because backend modules expose named `api.*` routes alongside context-specific `.page("<ctx>.modules.<feature>.<view>")` routes, multiple packaged apps (`main`, `admin`, `mobile`) configured in `sao.config.json` can share one Rust server while compiling completely separate UI shells.

### Next steps

Learn how contexts and presentation modes work in [Contexts](contexts), route-level RBAC in [Permissions & Route Matrix](permissions), or handlers in [Modules & Pages](modules-and-pages).
