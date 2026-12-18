---
title: Project Structure
description: Where Rust modules, .sao views, stylesheets, translations and generated platform outputs live.
---

# Project Structure

A Saola project combines a standard Laravel for Rust backend with organized context folders for frontend views, assets, translations and native platform wrappers.

## Repository layout

```text
my-app/
├── Cargo.toml
├── package.json
├── sao.config.json
├── lang/
│   ├── en/
│   │   └── web.json
│   └── vi/
│       └── web.json
├── resources/
│   ├── views/
│   │   └── _system/
│   │       └── app.html
│   └── saola/
│       └── web/
│           ├── app/
│           ├── assets/
│           │   └── css/
│           │       └── app.css
│           └── views/
│               ├── components/
│               ├── layouts/
│               │   └── site.sao
│               └── modules/
│                   └── home/
│                       └── index.sao
├── platforms/
│   ├── web/
│   │   └── generated/        # Build output (do not edit)
│   ├── tauri/
│   ├── ios/
│   └── android/
├── storage/
│   └── saola/
│       ├── dist-runtime.json
│       └── ui-libraries.json
└── src/
    ├── app.rs
    ├── saola.rs
    ├── modules/
    └── routes/
```

## Key directories

| Path | Purpose |
|---|---|
| `src/saola.rs` | Configures `SaolaServiceProvider`, contexts (`web`, `api`, `app`) and registered modules |
| `src/modules/` | Rust feature modules implementing `SaolaModule` (routes + page handlers) |
| `resources/saola/<context>/views/` | `.sao` layouts, components and module pages for each context |
| `resources/saola/<context>/assets/css/` | Stylesheets auto-discovered by `@saolabs/builder` and `rust-saoc native-build` |
| `lang/<locale>/<context>.json` | Translation dictionaries served per context (`trans('web.nav.home')`) |
| `resources/views/_system/app.html` | Root HTML shell used for SSR documents |
| `platforms/<target>/generated/` | Generated compiler output — never edit manually; always regenerated on build |

## Context view naming

View names use dot notation rooted at the context's `views/` directory:

- `resources/saola/web/views/layouts/site.sao` → `layouts.site` (`__layout__ + 'site'`)
- `resources/saola/web/views/components/docs-nav.sao` → `components.docs-nav` (`__component__ + 'docs-nav'`)
- `resources/saola/web/views/modules/docs/show.sao` → `web.modules.docs.show`

### Next steps

Dive into the view format in [The .sao File](sao-file).
