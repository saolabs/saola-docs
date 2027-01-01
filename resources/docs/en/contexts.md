---
title: Contexts & Presentation Modes
description: Separating web, admin, app, mobile, and api surfaces with ContextSpec, presentation modes, inheritance presets, and sao.config.json.
---

# Contexts & Presentation Modes

A **context** represents a distinct UI or API boundary in your application — for example `web` (public SSR website), `admin` (internal dashboard), `app` (desktop package), `mobile` (native mobile shell), or `api` (JSON endpoints).

Each context owns its own route namespace, views, presentation mode, router mode, and authentication mode while sharing backend domain modules (`SaolaModule`).

## Registering contexts in `src/saola.rs`

Configure contexts on `SaolaServiceProvider`:

```rust
use saola_kit::SaolaServiceProvider;
use saola_kit::context::{ContextSpec, ContextTarget};

pub fn provider() -> SaolaServiceProvider {
    SaolaServiceProvider::new()
        .with_context(
            ContextSpec::new("web")
                .with_target(ContextTarget::WebHydrate),
        )
        .with_context(
            ContextSpec::new("admin")
                .with_prefix("/admin")
                .with_target(ContextTarget::WebHydrate),
        )
        .with_context(
            ContextSpec::new("api")
                .with_prefix("/api")
                .with_target(ContextTarget::Api),
        )
        .with_minijinja_helpers()
}
```

### What a `ContextSpec` can say

| Method | Effect |
|---|---|
| `.with_prefix("/admin")` | URL prefix of every route in the context |
| `.with_hosts(["admin.example.com"])` | Serves the context on its own domain; `href()` from another context then gives the full address |
| `.with_target(ContextTarget::Api)` | A JSON API for callers with a token: Laravel's `api` middleware group, no session, no pages to package |
| `.json_only()` | Always answers JSON, errors included, while keeping the web session: for an API that the website and the apps share, see [Authentication](auth) |
| `.with_as("backoffice")` | First part of the route names, when it should differ from the context's name |
| `.with_priority(10)` | Registers the context before those with a lower number |
| `.with_links_rule(ContextLinksRule::Private)` | Keeps the context's route names out of what other contexts send to the browser |

`ContextTarget::WebHydrate` is the default: server-rendered HTML on the first load, then the JSON envelope (`{ data, view, auth, locale, site }`) for the SPA and for apps. `SpaOnly` and `Native` behave the same on the server; they only state what the context is for.

A context has no guard of its own here. Protect its routes with middleware or [permissions](permissions); the `guard` in `sao.config.json` tells a packaged app which sign-in it uses.

## Presentation modes & directory layout

Every context lives under `resources/saola/{context}/` using one of three presentation modes:

1. **`standalone` (Direct views — default for `app`, `mobile`, `admin`, and single-skin `web`)**:

   ```text
   resources/saola/{context}/
   ├── app/                  # TypeScript helpers, stores, services
   ├── assets/css/app.css    # Auto-discovered by saola dist & rust-saoc
   └── views/
       ├── components/
       ├── layouts/
       └── modules/
   ```

2. **`theme` (Multi-skin storefronts)**:

   ```text
   resources/saola/web/
   ├── app/
   └── themes/{theme}/
       ├── app/
       ├── assets/css/app.css
       └── views/modules/...
   ```

3. **`admin-theme` (Runtime admin-managed themes)**: switches active themes at runtime via `theme.manifest.json`, with `@saolabs/client` externalized from theme bundles.

> Keep all stylesheets inside `assets/css/` — never place loose `.css` files at the root of `resources/saola/{context}/` or `themes/{theme}/`, so `saola dist` and `rust-saoc native-build` discover them automatically.

## Context inheritance (`--extends`)

A context can extend another context (`mobile --extends app`): views, components, and layouts not overridden in `mobile` fall back cleanly to `app`. This keeps shared business components DRY while allowing target-specific screen overrides.

Code that several contexts share without inheriting goes in `resources/saola/_common/` and is imported as `@common/…`.

## Mapping contexts to apps & presets in `sao.config.json`

`sao.config.json` connects logical contexts to buildable products (`apps`) and targets (`web`, `desktop`, `macos`, `windows`, `linux`, `mobile`, `ios`, `android`):

```sh
# Generate sao.config.json from a preset
saola config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

| Preset | Contexts created | Target mapping |
|---|---|---|
| `native` | `web`, `app` | Web SSR, SwiftUI (iOS/macOS), Compose (Android), and the early [`native` engine](desktop) on Windows/Linux |
| `default` | `web`, `app` | `web -> ssr`, `desktop -> app (tauri)`, `mobile -> app (tauri)` |
| `unified` | `web` | Web SSR, Desktop Tauri, and Mobile Tauri all built from `web` |
| `split-mobile` | `web`, `app`, `mobile` (`extends app`) | Separate `desktop` and `mobile` Tauri/native contexts |
| `per-platform` | `web`, `desktop`, `ios`, `android` | Dedicated context per platform |
| `multi-app` | `web`, `app`, `mobile` (`extends app`), `admin`, `admin_mobile` (`extends admin`) | Two deliverable apps with separate bundle IDs and guards |

Every preset creates `standalone` contexts; to make one a `theme` context, write its entry again with `saola context:add web --mode theme --theme aurora --force`.

### CLI management commands

```sh
# Add a new context with scaffolded folders
saola context:add admin --mode standalone --mkdir

# Add an extra deliverable app product
saola app:add admin --title "My Admin" --id com.example.admin --context admin --guard admin

# Override a specific platform engine
saola app:target main ios --context web --engine swiftui

# Inspect resolved context/engine/auth table
saola config:show
```

### Locked inheritance & defaults

- **Target fallback**: `macos`/`windows`/`linux` → `desktop` → `app.context` → (`app` or `web`); `ios`/`android` → `mobile` → `app.context` → (`app` or `web`).
- **Auth mode**: `web (ssr)` defaults to `cookie` (HttpOnly session); `desktop`, `mobile`, `ios`, `android`, `macos`, `windows`, `linux`, and `web (spa)` default to `bearer`.
