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
                .with_guard("admin")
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

### `ContextTarget` options

| `ContextTarget` | Behavior |
|---|---|
| `WebHydrate` | Serves SEO-ready SSR HTML on initial browser loads and JSON envelopes (`{ data, view, auth, i18n }`) for SPA & native requests |
| `SpaShell` | Serves an empty shell HTML on browser loads and fetches view data dynamically from the client |
| `Api` | JSON-only routes without view rendering |

You can also scope a context by host/subdomain (`.with_domain("admin.example.com")`) so `href()` automatically generates absolute cross-domain URLs when linking between contexts.

## Presentation modes & directory layout

Every context lives under `resources/saola/{context}/` using one of three presentation modes:

1. **`standalone` (Direct views — default for `app`, `mobile`, `admin`, and single-skin `web`)**:

   ```text
   resources/saola/{context}/
   ├── app/                  # TypeScript helpers, stores, services
   ├── assets/css/app.css    # Auto-discovered by sao-dist & rust-saoc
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

> Keep all stylesheets inside `assets/css/` — never place loose `.css` files at the root of `resources/saola/{context}/` or `themes/{theme}/`, so `sao-dist` and `rust-saoc native-build` discover them automatically.

## Context inheritance (`--extends`)

A context can extend another context (`mobile --extends app`): views, components, and layouts not overridden in `mobile` fall back cleanly to `app`. This keeps shared business components DRY while allowing target-specific screen overrides.

## Mapping contexts to apps & presets in `sao.config.json`

`sao.config.json` connects logical contexts to buildable products (`apps`) and targets (`web`, `desktop`, `macos`, `windows`, `linux`, `mobile`, `ios`, `android`):

```sh
# Generate sao.config.json from a preset
cargo run -- saola:config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

| Preset | Contexts created | Target mapping |
|---|---|---|
| `native` | `web`, `app` | Web SSR + native SwiftUI (iOS/macOS), Compose (Android), native Rust (Windows/Linux) |
| `default` | `web` (`theme`), `app` (`standalone`) | `web -> ssr`, `desktop -> app (tauri)`, `mobile -> app (tauri)` |
| `unified` | `web` (`theme`) | Web SSR, Desktop Tauri, and Mobile Tauri all built from `web` |
| `split-mobile` | `web`, `app`, `mobile` (`extends app`) | Separate `desktop` and `mobile` Tauri/native contexts |
| `per-platform` | `web`, `desktop`, `ios`, `android` | Dedicated context per platform |
| `multi-app` | `web`, `app`, `admin`, `admin_mobile` | Two deliverable apps (`user` and `admin`) with separate bundle IDs and guards |

### CLI management commands

```sh
# Add a new context with scaffolded folders
cargo run -- saola:context:add admin --mode standalone --mkdir

# Add an extra deliverable app product
cargo run -- saola:app:add admin --title "My Admin" --id com.example.admin --context admin --guard admin

# Override a specific platform engine
cargo run -- saola:app:target main ios --context web --engine swiftui

# Inspect resolved context/engine/auth table
cargo run -- saola:config:show
```

### Locked inheritance & defaults

- **Target fallback**: `macos`/`windows`/`linux` → `desktop` → `app.context` → (`app` or `web`); `ios`/`android` → `mobile` → `app.context` → (`app` or `web`).
- **Auth mode**: `web (ssr)` defaults to `cookie` (HttpOnly session + CSRF); `desktop`, `mobile`, `ios`, `android`, `macos`, `windows`, `linux`, and `web (spa)` default to `bearer`.

### Next steps

Learn how vertical Rust features wire into contexts in [Modular Architecture](modular) and [Modules & Pages](modules-and-pages).
