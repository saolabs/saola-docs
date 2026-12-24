---
title: Web (SSR + SPA + SEO)
description: Building MiniJinja SSR templates and Vite SPA bundles, cache-busting, SEO setup (meta, hreflang, sitemap, robots.txt), and static SPA export.
---

# Web (SSR + SPA + SEO)

The `web` target compiles `.sao` views for Rust server-side rendering while bundling JavaScript and CSS with Vite so browsers receive instant HTML with seamless SPA hydration — with **no requirement** to install `saola-ui` or mobile SDKs.

## 1. Build the Web bundle

```bash
# Development build
cargo run -- saola:build web

# Production build (minified Vite assets)
cargo run -- saola:build web --release
```

Running `saola:build web`:
1. Exports the runtime route table to `storage/saola/dist-runtime.json`.
2. Compiles `.sao` views in the `web` context via `rust-saoc` into:
   - **MiniJinja** templates: `resources/views/web/` (and `resources/views/saolaui/` if using `saola-ui`).
   - **JS/TS** modules: `platforms/web/generated/js/`.
3. Bundles assets via Vite into `public/saola/web/web.js` and `public/saola/web/web.css`.

## 2. Serve & Cache-busting

```bash
# Local development
cargo run -- serve --host 127.0.0.1 --port 8030

# Production
cargo build --release
./target/release/my-app serve --host 0.0.0.0 --port 8030
```

> [!TIP]
> In `resources/views/_system/app.html`, append a version query string `?v=...` to `/saola/{{ saola_context }}/{{ saola_context }}.css?v=...` and `.js?v=...` on releases so browsers never pair old cached CSS/JS with new SSR HTML.

## 3. Export Static SPA (`sao-dist`)

If you want to host the frontend as a standalone static SPA (Nginx, Cloudflare Pages, CDN) talking to your Rust API:

```bash
cargo run -q -- saola:export-dist
SAOLA_DIST_API_URL=https://api.example.com npx sao-dist --app main:web --mode spa
```

`sao-dist` configures the client router, injects the absolute `apiUrl`, and switches authentication to Bearer tokens.

## 4. SEO Setup (`meta`, `hreflang`, `sitemap.xml`, `robots.txt`)

Because `ContextTarget::WebHydrate` returns full HTML for every GET request:

- **Per-page meta tags**: Declare inside `<template>` in your `.sao` view:
  ```sao
  @section('meta:title', page.title + ' — ' + trans('web.name'))
  @section('meta:description', page.description)
  @section('meta:canonical', seo.canonical)
  ```
- **Multi-language (`hreflang`)**: `resources/views/_system/app.html` iterates `seo.alternates` to emit `<link rel="alternate" hreflang="...">` and `x-default`.
- **Crawlable links**: Use `<a href="{{ href(...) }}">` or `saolaui::NavItem :to` so primary links render as standard `<a>` tags.
- **`robots.txt` and `sitemap.xml`**: Expose `/robots.txt` (`Allow: /`, disallow `/admin` and `/api/`, point to `Sitemap: <APP_URL>/sitemap.xml`) and `/sitemap.xml` (`application/xml`).
