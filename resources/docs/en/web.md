---
title: Web
description: Building web SSR and SPA assets with Vite, serving static bundles and configuring SEO routes.
---

# Web

The `web` target compiles `.sao` views for Rust SSR and bundles client JavaScript and CSS via Vite so browsers receive instant HTML followed by full SPA interactivity.

## Building web assets

```bash
cargo run -- saola:build web
```

Under the hood, `saola:build web`:

1. Compiles all `.sao` views in the configured web context into `platforms/web/generated/blade/` (MiniJinja templates) and `platforms/web/generated/js/` (JS/TS modules).
2. Copies `saola-ui` stylesheets and runs Vite to emit optimized assets under `platforms/web/generated/public/saola/<context>/`.

## Running the server

```bash
cargo run -- serve --host 127.0.0.1 --port 8000
```

In production, build the release binary alongside the compiled web assets:

```bash
cargo run -- saola:build web --release
cargo build --release
```

## SEO, `robots.txt` and `sitemap.xml`

Because `WebHydrate` contexts render real HTML on GET requests:

- Every page sets `<title>`, `<meta name="description">`, and `<link rel="canonical">` via `@section('meta:...')`.
- Multilingual sites emit `<link rel="alternate" hreflang="...">` tags in `_system/app.html` and expose `/sitemap.xml` with `xhtml:link` alternates.
- All primary links (`<a href="{{ href(...) }}">` and `saolaui::NavItem :to`) render standard `<a>` elements with crawlable URLs.

### Next steps

Package your app for macOS, Windows and Linux in [Desktop](desktop).
