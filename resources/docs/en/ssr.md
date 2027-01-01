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
<html lang="{{ saola_locale | default('en') }}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{% block section__meta_title %}{{ saola_title | default("App", true) }}{% endblock %}</title>
  {{ vite(["resources/saola/web/assets/css/app.css", "resources/js/web.ts"]) }}
  {% block head_assets %}{% endblock %}
</head>
<body>
  {%- set page_body %}{% block page %}{% endblock %}{% endset %}
  <div id="app-root" data-server-rendered="{{ 'true' if page_body else 'false' }}">{{ page_body }}</div>
  <script>window.APP_CONFIGS = {{ saola_boot_json | safe }};</script>
  {% if saola_ssr_boot_json %}<script type="application/json" data-ref="saola-ssr">{{ saola_ssr_boot_json | safe }}</script>{% endif %}
</body>
</html>
```

- `{% block page %}` receives the page. `head_assets` receives the `<style>` blocks of its views, so the first paint already has them.
- `vite([...])` prints the script and stylesheet tags: from the Vite server during `npm run dev`, from `public/build` in production.

`saola install` writes this file and it is yours to edit. The installed copy also links the packaged files of the other contexts. A project created with `saola-kit` older than 0.9 links `/saola/<context>/<context>.css` and `.js` here instead.

## Meta sections from `.sao` pages

Pages declare `<head>` metadata using `@section(...)`:

```sao
@section('meta:title', page.title + ' — ' + trans('web.name'))
@section('meta:description', page.description)
@section('meta:canonical', seo.canonical)
```

Each one fills the block of the same name in `_system/app.html`. The installed shell has `section__meta_title`; add the others where you want them:

```html
<meta name="description" content="{% block section__meta_description %}{% endblock %}">
<link rel="canonical" href="{% block section__meta_canonical %}{% endblock %}">
```

## How hydration connects

1. `rust-saoc` compiles each `.sao` view into both a MiniJinja template (for Rust) and a JS/TS component module (for Vite).
2. `saola-kit` writes the page's data and the runtime context (`routes`, `i18n`, `site`, `auth`) into `APP_CONFIGS`. The small `saola-ssr` tag only says which view to hydrate, and where.
3. When `@saolabs/client` loads in the browser, it attaches event listeners, initializes `@state` and `@computed` values from the serialized props, and activates SPA navigation.

## `@await` and `SaolaPageData`

Add `@await`, after the declarations, to any page whose data comes from a Rust handler. On Web SPA navigation, `@saolabs/client` waits for the JSON envelope before mounting the new view. On SwiftUI and Jetpack Compose, `SaolaPageData` renders immediately using `@props` defaults and refreshes as soon as `GET <apiUrl><route.path>` resolves.
