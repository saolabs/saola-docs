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

Use versions that belong together in `Cargo.toml`: `laravel-rust = "0.7"`, `saola-kit = "0.9"`, `saola-ui = "0.4"`, and `0.5` for `saola-admin` and `saola-permission`.

## 2. Broken layout or unresponsive buttons after deploy

- **Only part of the build was deployed**: `saola build web` writes `public/build` and `resources/views/<context>` together. Deploy both from the same build, or the script will not match the server's HTML.
- **Missing cache-busting (projects created before `saola-kit` 0.9)**: their shell loads `web.css` and `web.js` under fixed names, so add `?v=...` to both in `resources/views/_system/app.html`. From 0.9 the file names carry a hash and this is not needed.
- **View missing `_system/app.html` wrapper**: Inspect page source; if `<script type="module">` is missing, `rust-saoc` on `PATH` is likely outdated. Reinstall and rebuild:
  ```bash
  cargo install saola-compiler --force
  saola build web
  ```

## 3. `saola check` warns about `window`, `document`, or `fetch`

Shared `.sao` code must not touch DOM or browser globals so it can compile to SwiftUI/Compose:
- Use `@state` / `@bind` instead of direct DOM queries.
- Use `App.Http` instead of `fetch`, `App.Router` instead of `window.location`, and `App.Storage` instead of `localStorage` on iOS and Android ([on the web](state)).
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

## 7. `saola dist` rejects build due to hardcoded URLs

`saola dist` blocks `href="/x"`, `navigate('/x')`, and `'/api/...'`. Replace them with `href('<route name>', params)`, or `go('<route name>', params)` to open a page from a script. See [URL & Route Rules](url-and-routes).

## 8. Packaged Desktop / Mobile app cannot reach API

1. Ensure `SAOLA_DIST_API_URL` is an absolute URL (`https://api.example.com`).
2. Ensure your API server's CORS allows the shell origin:
   - Tauri (macOS/Linux): `tauri://localhost`
   - Tauri (Windows): `http://tauri.localhost`
   - Electron: `app://saola`

## 9. `saola agents` reports `differs`

An agent guide file in `.agents/` or `CLAUDE.md` was edited locally or came from an older release. Rename or back it up, rerun `saola agents`, and diff the two versions.

## 10. `UNSUPPORTED` when building for Windows or Linux

The `native` engine cannot draw most real screens on these systems yet. Switch them to Tauri with `saola app:target main windows --engine tauri` (and `linux`): see [Desktop](desktop).
