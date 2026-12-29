---
title: SSR & Hydration
description: How _system/app.html, MiniJinja SSR rendering, APP_CONFIGS boot payloads and browser hydration work together.
---

# SSR & Hydration

On the web, Saola renders complete HTML on the Rust server for fast first paint and search-engine indexing, then hydrates the existing DOM in the browser without discarding elements.

## The system HTML shell (`_system/app.html`)

Every SSR page wraps its rendered layout inside `resources/views/_system/app.html`:

```html
<!doctype html>
<html lang="{{ locale }}">
<head>
  <meta charset="utf-8">
  <title>{{ page_title | trim }}</title>
  {{ vite(["resources/saola/web/assets/css/app.css", "resources/js/web.ts"]) }}
</head>
<body>
  <div id="app-root" data-server-rendered="{{ 'true' if page_body else 'false' }}">{{ page_body }}</div>
  <script>window.APP_CONFIGS = {{ saola_boot_json | safe }};</script>
  {% if saola_ssr_boot_json %}<script type="application/json" data-ref="saola-ssr">{{ saola_ssr_boot_json | safe }}</script>{% endif %}
</body>
</html>
```

`vite([...])` prints the script and stylesheet tags: from the Vite server during `npm run dev`, from `public/build` in production. `saola install` writes this file and it is yours to edit. A project created with `saola-kit` older than 0.9 links `/saola/<context>/<context>.css` and `.js` here instead.

## Meta sections from `.sao` pages

Pages declare `<head>` metadata using `@section(...)`:

```sao
@section('meta:title', page.title + ' — ' + trans('web.name'))
@section('meta:description', page.description)
@section('meta:canonical', seo.canonical)
```

These map directly to `{% block section__meta_title %}`, `{% block section__meta_description %}`, and `{% block section__meta_canonical %}` in `_system/app.html`.

## How hydration connects

1. `rust-saoc` compiles each `.sao` view into both a MiniJinja template (for Rust) and a JS/TS component module (for Vite).
2. `saola-kit` serializes the page's props (`@props`) and runtime context (`routes`, `i18n`, `site`, `auth`) into `saola-ssr` and `APP_CONFIGS`.
3. When `@saolabs/client` loads in the browser, it attaches event listeners, initializes `@state` and `@computed` values from the serialized props, and activates SPA navigation.

## `@await` and `SaolaPageData`

Add `@await`, after the declarations, to any page whose data comes from a Rust handler. On Web SPA navigation, `@saolabs/client` waits for the JSON envelope before mounting the new view. On SwiftUI and Jetpack Compose, `SaolaPageData` renders immediately using `@props` defaults and refreshes as soon as `GET <apiUrl><route.path>` resolves.
