---
title: Permissions & Route Matrix
description: Single-source-of-truth RBAC route permissions with saola-permission, PermissionSubject, enforcement, and hiding the links a person cannot open.
---

# Permissions & Route Matrix

With the `permission` feature enabled on `saola-kit`, you declare route authorization **once** on `ContextRoutes`: Saola then checks every request (`401`/`403`/`200`) and lists the routes in one permission matrix, which your admin pages and menus read.

## 1. Enable the feature & implement `PermissionSubject`

Add the crate and its feature:

```bash
cargo add saola-permission
```

```toml
saola-kit = { version = "0.9", features = ["page", "tokens", "module", "permission"] }
```

Register the provider in `src/app.rs`, next to your own:

```rust
use saola_permission::PermissionServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(crate::saola::provider());
        providers.add(PermissionServiceProvider::new());
    })
```

Create its tables in a migration:

```rust
use laravel::db::Transaction;
use saola_permission::{PermissionTables, SubjectKeyType, create_permission_tables};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    create_permission_tables(tx, &PermissionTables::default(), SubjectKeyType::Uuid).await
}
```

Tell it how to recognise your user model:

```rust
use saola_permission::{PermissionSubject, SubjectId};

impl PermissionSubject for User {
    fn permission_subject_id(&self) -> SubjectId {
        SubjectId::Text(self.id.to_string())
    }

    fn permission_subject_type(&self) -> &'static str {
        "User"
    }
}
```

With a numeric `users.id`, use `SubjectKeyType::Int` in the migration, `.with_subject_key_type(SubjectKeyType::Int)` on the provider and `SubjectId::Int(self.id)` here.

## 2. Declare permissions inside `SaolaModule::routes`

Use `ctx.enforce_with::<User>()`, context/group `ctx.require(...)`, and `.permission(...)` on routes inside `SaolaModule`:

```rust
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_permission::Operation;

pub struct CategoriesModule;

impl SaolaModule for CategoriesModule {
    fn name(&self) -> &'static str {
        "categories"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if !ctx.is("admin") {
            return;
        }
        ctx.enforce_with::<User>();

        // Require Access on admin, plus per-route operations inside the module
        ctx.require(&[Operation::Access], |ctx| {
            ctx.module("categories", "/categories", |m| {
                m.get("/", handlers::index)
                    .permission(&[Operation::Read])
                    .name("index");
                m.delete("/{id}", handlers::destroy)
                    .permission(&[Operation::Delete])
                    .name("delete");
                m.get("/open", handlers::open_to_admins)
                    .name("open");
            });
        });

        // Routes outside ctx.require() stay unrestricted and excluded from the matrix
        ctx.module("public", "/public", |m| {
            m.get("/", handlers::public_info).name("index");
        });
    }
}
```

`.permission(...)` comes before `.name(...)`. `ctx.module_with("reports", "/reports", &[Operation::Access], |m| …)` declares an operation for a whole module.

## 3. What this gives you

1. **Runtime enforcement**: unauthenticated callers receive `401`; authenticated users lacking the required `Operation` receive `403`.
2. **A permission matrix**: every route inside `ctx.require` or with `.permission(...)` is listed with the operations it needs, so an admin page can assign roles module by module.

## 4. Hide links a person cannot open

The server refuses the request either way, but a menu should not offer the page. Ask before you render:

```rust
use saola_kit::context::router::SharedRouteIndex;
use saola_permission::{PermissionManager, RouteAccess};

async fn can_open(user: &User, route: &str) -> laravel::Result<bool> {
    let permissions = laravel::resolve::<SharedRouteIndex>().await?.permissions();
    let manager = laravel::resolve::<PermissionManager>().await?;
    RouteAccess::new(permissions, (*manager).clone())
        .can(route, Some(user), false, false)
        .await
}
```

Pass the answer to the view with the page data, `json!({ "canCategories": can_open(&user, "admin.categories.index").await? })`, and wrap the link in `#if="canCategories"`. A route outside the matrix counts as closed; pass `true` as the third argument to count it as open.

`RouteAccess::split(Some(user))` returns every route name the person may open, with a whole open group shortened to `admin.categories.*`.
