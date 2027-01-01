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

Version 0.5 needs `laravel-rust` 0.7 and `saola-kit` 0.9.

The crate also carries the UI, and `saola compile` merges it with your own views. Nothing is copied: a link named `.saola-admin` (keep it out of git) points at the crate Cargo downloaded. Make it with a small script:

```bash
#!/usr/bin/env bash
# scripts/link-admin.sh: point .saola-admin at the copy of saola-admin in Cargo.lock
set -euo pipefail
cd "$(dirname "$0")/.."
dir="${SAOLA_ADMIN_DIR:-$(cargo metadata --format-version 1 --locked | node -e '
  const { packages } = JSON.parse(require("fs").readFileSync(0, "utf8"))
  const { manifest_path } = packages.find((p) => p.name === "saola-admin")
  console.log(require("path").dirname(manifest_path))')}"
ln -sfn "$(cd "$dir" && pwd)" .saola-admin
```

Call it before every step that reads the UI: `predev`, `prebuild:sao`, `prebuild` and `precheck` in `package.json`. To work on a local copy of the package, set `SAOLA_ADMIN_DIR=../saola-admin` for that command.

Then list the sources in [sao.config.json](configuration), the package first. A later folder wins:

```json
{
  "serverViews": {
    "contexts": {
      "admin": [
        ".saola-admin/resources/saola/admin/themes/{theme}/views",
        "resources/saola/admin/themes/{theme}/views",
        "resources/saola/admin/views"
      ]
    }
  }
}
```

In `vite.config.ts` and `tsconfig.json`, point the import name `@sao/admin` at `.saola-admin/resources/saola/admin`.

## Package and project boundary

| The package owns | Your project provides |
|---|---|
| Theme views, TypeScript, CSS; JSON contracts; the names of the `admin.*` lang keys | The `User` model and guard, permissions (`ResourceAuthorizer`, `RecordGuard`) |
| Shell, Settings, media and language pages | Menu, settings groups, resource definitions, business screens, and the text of those keys in `lang/<locale>/admin.json` |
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
