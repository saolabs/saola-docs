---
title: Admin area (saola-admin)
description: Shared settings, resource/CRUD, media, languages and admin UI; what the package owns and what your project provides.
---

# Admin area (`saola-admin`)

`saola-admin` is the shared admin area for Saola apps on Laravel for Rust: a Rust crate for the server plus `.sao` + TypeScript/CSS UI sources.

## What is in it

| Part | Content |
|---|---|
| Settings | Registry, schema, database store, JSON API with revisions |
| Resource / CRUD | Lists, forms, filters, sorting, pagination, bulk actions, revisions, audit, record guards |
| Media | File library, binary signature checks on upload, soft delete |
| Languages | Locale policy, export → preview → draft → publish |
| UI | `classic` and `material` themes, the `App.Admin` client controller |

## Add the crate

```bash
cargo add saola-admin --features database-postgres
```

The UI is not copied into your project: `saola compile` merges the package sources (by default the sibling `../saola-admin`, override with `SAOLA_ADMIN_DIR`) with your own views. Declare them under `serverViews.contexts.admin` in [sao.config.json](configuration); this needs `@saolabs/builder` 1.18 or newer.

## Package and project boundary

| The package owns | Your project provides |
|---|---|
| Theme views, TypeScript, CSS; JSON contracts; `admin.*` lang keys | The `User` model and guard, permissions (`ResourceAuthorizer`, `RecordGuard`) |
| Shell, Settings, media and language pages | Menu, settings groups, resource definitions, business screens |
| `admin.pages.*` view names | URLs, route names, middleware, migrations for the `saola_*` tables |

The project implements the `saola_admin::panel::AdminHost` trait once, then calls `panel::page`, `panel::home`, `panel::settings_show` from its handlers.

## Overriding the UI

Priority, lowest first:

1. The package's `themes/<theme>/views/**`.
2. Your `resources/saola/admin/themes/<theme>/views/**`: overrides a view at the same path.
3. Your `resources/saola/admin/views/**`: your own views for every theme.

Choose the theme in `resources/saola/admin/context.manifest.json`:

```json
{ "context": "admin", "contract": 1, "defaultTheme": "material" }
```

`resources/js/app.ts` imports `@sao/admin/themes/<theme>/app/bundle`; that theme must equal `defaultTheme`.
