---
title: Troubleshooting
description: Common errors when installing, compiling .sao views, hydrating, caching assets, configuring CORS, and packaging Saola apps — and how to fix them.
---

# Troubleshooting

## 1. Duplicate `laravel-rust` or `saola-ui` version mismatch

If Cargo pulls two versions of `laravel-rust` or mismatches local `saola-ui`, inspect the dependency tree:

```bash
cargo tree -d
```

Align `Cargo.toml` versions with the ecosystem (e.g., `laravel-rust = "0.4"`, `saola-kit = "0.8"`, `saola-ui = "0.3"` when pointing to `../saola-ui`).

## 2. Broken layout or unresponsive buttons after deploy

- **Missing cache-busting**: If a new release is deployed without `?v=...` on `web.css`/`web.js` in `resources/views/_system/app.html`, browsers may pair cached JS with new SSR HTML and misalign hydration markers.
- **View missing `_system/app.html` wrapper**: Inspect page source; if `<script type="module">` is missing, `rust-saoc` on `PATH` is likely outdated. Reinstall and rebuild:
  ```bash
  cargo install saola-compiler --force
  cargo run -- saola:build web
  ```

## 3. `rust-saoc lint` warns about `window`, `document`, or `fetch`

Shared `.sao` code must not touch DOM or browser globals so it can compile to SwiftUI/Compose:
- Use `@state` / `@bind` instead of direct DOM queries.
- Use `App.Http` instead of `fetch`, `App.Router` instead of `window.location`, `App.Storage` instead of `localStorage`.
- Move browser-only code into `*.web.ts` files.

## 4. Startup error `cache store ... isn't defined`

The in-memory cache store is named `memory`, not `array`.

## 5. Unnamed non-API route error

`Routes outside the api context must be named with .name(..)`: add `.name("route_name")` to every route in `web`, `admin`, `app`, and `mobile` contexts.

## 6. `href(...)` errors at compile time or runtime

| Message | Cause & Fix |
|---|---|
| `route not defined` | Misspelled route name, or module not registered in that context |
| `is ambiguous` | Multiple contexts define the same short name; qualify it, e.g. `web.notes.index` |
| `Missing required parameter` | Pass all route params: `href('notes.show', { id: note.id })` |

## 7. `sao-dist` rejects build due to hardcoded URLs

`sao-dist` blocks `href="/x"`, `navigate('/x')`, and `'/api/...'`. Replace them with `href('<route name>', params)` or `App.Router.href(...)` / `App.Router.go(...)`. See [URL & Route Rules](url-and-routes).

## 8. Packaged Desktop / Mobile app cannot reach API

1. Ensure `SAOLA_DIST_API_URL` is an absolute URL (`https://api.example.com`).
2. Ensure your API server's CORS allows the shell origin:
   - Tauri (macOS/Linux): `tauri://localhost`
   - Tauri (Windows): `http://tauri.localhost`
   - Electron: `app://saola`

## 9. `saola:agents` reports `differs`

An agent guide file in `.agents/` or `CLAUDE.md` was edited locally or came from an older release. Rename or back it up, rerun `cargo run -- saola:agents`, and diff the two versions.
