---
title: Permissions & Route Matrix
description: Single-source-of-truth RBAC route permissions with saola-permission, PermissionSubject, enforcement, and automatic client ability filtering.
---

# Permissions & Route Matrix

With the `permission` feature enabled on `saola-kit`, you declare route authorization **once** on `ContextRoutes`: Saola automatically enforces HTTP access checks (`401`/`403`/`200`), populates the central permission matrix (`PermissionTables`), and filters exported client links by the active user's abilities.

## 1. Enable the feature & implement `PermissionSubject`

Enable `permission` in `Cargo.toml`:

```toml
saola-kit = { version = "0.6", features = ["page", "tokens", "module", "permission"] }
```

Implement `PermissionSubject` on your authenticatable user model:

```rust
use saola_permission::{PermissionSubject, SubjectId};

impl PermissionSubject for User {
    fn permission_subject_id(&self) -> SubjectId {
        SubjectId::Int(self.id)
    }

    fn permission_subject_type(&self) -> &'static str {
        "App\\Models\\User"
    }
}
```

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

## 3. What this gives you automatically

1. **Runtime enforcement**: unauthenticated callers receive `401`; authenticated users lacking the required `Operation` receive `403`.
2. **Permission matrix generation**: every route attached to `ctx.require` / `.permission(...)` registers into `PermissionManager` so admin UIs can assign roles to modules cleanly.
3. **Client route visibility filtering**: `APP_CONFIGS` / exported route link lists omit protected links when the signed-in user lacks ability, keeping navigation menus accurate without manual duplicated checks.

### Next steps

See how module handlers load paginated data cleanly in [Repositories & Data Masks](repositories-and-masks).
