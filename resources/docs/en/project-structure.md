---
title: Project Structure
description: Where Rust modules, .sao views, stylesheets, translations and generated platform outputs live.
---

# Project Structure

A Saola project combines a standard Laravel for Rust backend with organized context folders for frontend views, assets, translations and native platform wrappers. `saola install` creates the first files; the other folders appear as you need them.

## Repository layout

```text
my-app/
├── Cargo.toml
├── package.json
├── sao.config.json
├── .env.production           # Server address of releases
├── vite.config.ts
├── vite.saola.ts
├── lang/
│   ├── en/
│   │   └── web.json
│   └── vi/
│       └── web.json
├── resources/
│   ├── js/
│   │   ├── web.ts            # Browser entry, bundled by Vite
│   │   └── saola/            # Compiled view modules (do not edit)
│   ├── views/
│   │   ├── _system/
│   │   │   └── app.html
│   │   └── web/              # Compiled templates (do not edit)
│   └── saola/
│       ├── _common/          # Code every context shares
│       ├── web/
│       │   ├── app/
│       │   ├── assets/
│       │   │   └── css/
│       │   │       └── app.css
│       │   └── views/
│       │       ├── components/
│       │       ├── layouts/
│       │       │   └── site.sao
│       │       └── modules/
│       │           └── home/
│       │               └── index.sao
│       ├── app/              # Same folders as web/
│       └── mobile/
├── platforms/
│   ├── web/
│   │   └── generated/        # Build output (do not edit)
│   ├── tauri/
│   ├── apple/                # Xcode project for iOS and macOS
│   └── android/
├── public/
│   └── build/
├── storage/
│   └── saola/
│       ├── dist-runtime.json
│       └── ui-libraries.json
├── tsconfig.json             # Needed to translate scripts for iOS, macOS and Android
└── src/
    ├── app.rs
    ├── saola.rs
    ├── modules/
    └── routes/
```

## Key directories

| Path | Purpose |
|---|---|
| `src/saola.rs` | Configures `SaolaServiceProvider`, contexts (`web`, `app`, `mobile`, `api`) and registered modules |
| `src/modules/` | Rust feature modules implementing `SaolaModule` (routes + page handlers) |
| `resources/saola/<context>/app/` | Client-side services and helpers (data handling, interaction) for that context across web and other platforms (code shared by every context goes in `resources/saola/_common/`, imported as `@common/…`) |
| `resources/saola/<context>/views/` | `.sao` layouts, components and module pages for each context |
| `resources/saola/<context>/assets/css/` | Stylesheets auto-discovered by `@saolabs/builder` and `rust-saoc native-build` |
| `lang/<locale>/<context>.json` | Translation dictionaries served per context (`trans('web.nav.home')`) |
| `resources/views/_system/app.html` | Root HTML shell used for SSR documents |
| `resources/js/web.ts`, `vite.saola.ts` | Browser entry of the `web` context and the import names Vite needs (`@web/…`) |
| `resources/views/<context>/`, `resources/js/saola/<context>/` | Output of `saola compile`: commit it, never edit it |
| `public/build/` | Script and styles of the website, written by `saola build web` |
| `.env.production` | `SAOLA_DIST_API_URL` for `saola build --release`; public settings only |
| `platforms/<name>/generated/` | Generated code of the app builds — never edit manually; always regenerated on build |

## Context view naming

A view name is the context, then the path inside its `views/` folder, joined with dots:

- `resources/saola/web/views/layouts/site.sao` → `web.layouts.site` (`__layout__ + 'site'`)
- `resources/saola/web/views/components/docs-nav.sao` → `web.components.docs-nav` (`__component__ + 'docs-nav'`)
- `resources/saola/web/views/modules/docs/show.sao` → `web.modules.docs.show`
