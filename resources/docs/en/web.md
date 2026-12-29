---
title: Web (SSR + SPA + SEO)
description: Building MiniJinja SSR templates and Vite SPA bundles, cache-busting, SEO setup (meta, hreflang, sitemap, robots.txt), and static SPA export.
---

# Web (SSR + SPA + SEO)

The `web` target compiles `.sao` views for Rust server-side rendering while bundling JavaScript and CSS with Vite so browsers receive instant HTML with seamless SPA hydration — with **no requirement** to install `saola-ui` or mobile SDKs.

## 1. Develop

```bash
npm run dev
```

This runs the server, the queue, the `.sao` compiler and Vite together. Saving a `.sao` file compiles it, and the page reloads with the new server HTML and script. If a view fails to compile, the `sao` lines of the output say where. Types are checked separately with `saola check`.

## 2. Build and serve

```bash
saola build web
cargo build --release
./target/release/my-app serve --host 0.0.0.0 --port 8030
```

`saola build web` does two things:

1. `saola compile` turns the views of the `web` context into **MiniJinja** templates in `resources/views/web/` and **TypeScript** modules in `resources/js/saola/web/`. Commit both; the server then runs without Node.
2. `npm run build` lets Vite bundle `resources/js/web.ts` and `resources/saola/web/assets/css/app.css` into `public/build/`.

The shell `resources/views/_system/app.html` loads that bundle with `vite([...])`. File names carry a hash, so a browser never pairs an old script with new HTML.

> [!NOTE]
> A project created with `saola-kit` older than 0.9 loads `/saola/web/web.js` and `/saola/web/web.css` from its shell. It still builds, into `public/saola/web/`. There, add `?v=...` to both addresses on every release, and run `saola build web` after each change because `npm run dev` does not refresh those files.

## 3. Export Static SPA (`saola dist`)

If you want to host the frontend as a standalone static SPA (Nginx, Cloudflare Pages, CDN) talking to your Rust API:

```bash
saola export-dist
SAOLA_DIST_API_URL=https://api.example.com saola dist web
```

The files land in `build/web`. To make a context always static, give its target the `spa` mode in `sao.config.json` (`{ "context": "admin", "mode": "spa" }`) and use `saola build`.

`saola dist` configures the client router, injects the absolute `apiUrl`, and switches authentication to Bearer tokens. On the server, allow the site's origin in `src/config/cors.rs`; if the site also writes to routes of the `web` context, list it in `SameOrigin::new().trust([...])` too.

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
