# Saola Docs

Introduction and documentation site for the Saola ecosystem (Laravel for Rust + Saola Kit + Saola Client), replacing saola.saolabs.org. The same `.sao` views ship as a packaged desktop/mobile app.

Created with `laravel new saola-docs --rust` and `saola install`.

## Run

Needs Rust 1.99+, Node.js 22.12+, `rust-saoc` (`cargo install saola-compiler`) and the `saola` command (`npm install -g @saolabs/builder`).

```sh
cp -n .env.example .env
npm install
cargo run -- key:generate
cargo run -- migrate
npm run build          # saola build web: SSR templates + client bundle
cargo run -- serve --host 127.0.0.1 --port 8030
```

## Languages and URLs

English is the default and has no prefix; Vietnamese lives under `/vi`.

| Page | English | Vietnamese |
|---|---|---|
| Home | `/` | `/vi` |
| Docs | `/docs/{slug}` | `/vi/docs/{slug}` |

- Languages are listed in `LOCALES` (`src/modules/mod.rs`). Each page route is registered once per language; route names get the language prefix (`docs.show`, `vi.docs.show`).
- UI texts follow the context: `lang/<locale>/<context>.json` is the `<context>.*` branch, e.g. `trans('web.nav.docs')`, `trans('app.tagline')`. Each context's client receives only its own branch. Strings only.
- Docs content: `resources/docs/<locale>/<slug>.md` with front matter `title` / `description`; order and sections in `resources/docs/nav.json`. A page missing in a language shows the English text with a notice, and its canonical points to the English page.

## SEO

Every page is server-rendered (Jinja compiled from `.sao`) and hydrated by the client. `resources/views/_system/app.html` prints `<html lang>`, title, description, canonical, `hreflang` alternates (+ `x-default`) and Open Graph. `/sitemap.xml` lists every page in every language with its alternates; `/robots.txt` points to it. Absolute URLs come from `APP_URL`.

## Apps

`sao.config.json` (preset `split-mobile`, id `org.saolabs.docs`): `web` is the site, `app` the desktop app (Tauri), `mobile` the mobile app. `dist.locales` lists the languages a packaged app carries (needs a saola-kit release after 0.6.1; 0.6.1 packs the default language only).

```sh
npm run dist:app       # build/tauri/app
npm run desktop        # Tauri dev
npm run desktop:build  # installers in build/desktop
saola app:target main ios --context mobile --engine swiftui   # switch a target to native
```

## Layout

| Path | Role |
|---|---|
| `src/saola.rs` | contexts `web`, `app`, `mobile`, `api`; project `lang/`; modules |
| `src/modules/home` | home page, `robots.txt`, `sitemap.xml` |
| `src/modules/docs` | docs pages (Markdown → HTML, table of contents) |
| `resources/saola/web/views` | `layouts/site.sao`, `modules/home/index.sao`, `modules/docs/show.sao` |
| `resources/saola/web/assets/css/app.css` | site styles (light/dark) |

```sh
cargo test
cargo clippy --all-targets
```
