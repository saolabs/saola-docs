# Saola Docs

Introduction and documentation site for the Saola ecosystem (Laravel for Rust + Saola Kit + Saola Client), replacing saola.saolabs.org. The same `.sao` views ship as a packaged desktop/mobile app.

Created with `laravel new saola-docs --rust` and `saola install`.

## Run

Needs Rust 1.99+, Node.js 22.12+, and the `saola` command with its compiler (`cargo install saola-compiler`).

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
| Saola UI catalog | `/ui/{group}` | `/vi/ui/{group}` |
| Examples | `/examples` | `/vi/examples` |
| Downloads (website only) | `/downloads` | `/vi/downloads` |

- Languages are listed in `LOCALES` (`src/modules/mod.rs`). Each page route is registered once per language; route names get the language prefix (`docs.show`, `vi.docs.show`).
- UI texts follow the context: `lang/<locale>/<context>.json` is the `<context>.*` branch, e.g. `trans('web.nav.docs')`. Each context's client receives only its own branch. Strings only.
- Docs content: `resources/docs/<locale>/<slug>.md` with front matter `title` / `description`; order and sections in `resources/docs/nav.json`. A page missing in a language shows the English text with a notice, and its canonical points to the English page.

## SEO

Every page is server-rendered (Jinja compiled from `.sao`) and hydrated by the client. `resources/views/_system/app.html` prints `<html lang>`, title, description, canonical, `hreflang` alternates (+ `x-default`) and Open Graph. `/sitemap.xml` lists every page in every language with its alternates; `/robots.txt` points to it. Absolute URLs come from `APP_URL`.

## Apps

`sao.config.json` (id `org.saolabs.docs`): one `web` context drives the website, the Tauri desktop app, and the native targets (`macos`/`ios` on SwiftUI, `android` on Jetpack Compose). `dist.locales` lists the languages a packaged app carries (`en`, `vi`).

```sh
saola check            # .sao syntax and web-only APIs
npm run dist:app       # build/tauri/app
npm run desktop        # Tauri dev
npm run desktop:build  # installers in build/desktop
saola build main:ios   # native iOS app (SwiftUI)
saola build main:android # native Android app (Compose)
```

### Release the apps

```sh
export SAOLA_DIST_API_URL=https://saola.saolabs.org   # the server the apps load pages from
saola build main:macos --release
saola build main:android --release                     # needs the signing key, see platforms/android/keystore.properties.example
gh workflow run installers.yml -f api_url=$SAOLA_DIST_API_URL   # Windows and Linux, on GitHub
gh run download <run id> -D build/installers
npm run downloads                                      # build/downloads/ and resources/downloads.json
gh release create v<version> build/downloads/*
```

Then commit `resources/downloads.json` and deploy. The links on `/downloads` work once the GitHub release exists. Without a paid Apple account there is no iOS download.

## Layout

| Path | Role |
|---|---|
| `src/saola.rs` | contexts `web`, `api`; modules |
| `src/modules/home` | home page, `robots.txt`, `sitemap.xml` |
| `src/modules/docs` | docs pages (Markdown → HTML, table of contents) |
| `src/modules/ui` | `/ui` catalog: names, texts and examples in `catalog.rs`; props, events and slots come from the specs of the installed `saola-ui` (`build.rs`) |
| `src/modules/examples` | example pages |
| `src/modules/downloads` | `/downloads`, from `resources/downloads.json`; the apps have neither the page nor its menu entries |
| `resources/saola/web/views` | `layouts/site.sao`, `modules/{home,docs,ui,examples}`, `components/ui-demo.sao` (live previews of `/ui`) |
| `resources/saola/web/assets/css/app.css` | site styles (light/dark) |

```sh
cargo test
cargo clippy --all-targets
```

## Deploy

```sh
npm run deploy -- --check   # every step except replacing the live site
npm run deploy
```

`scripts/deploy.sh` needs Docker, `gh` and a `.deploy.env` (copy `.deploy.env.example`; it stays out of git). The commit must be pushed and its CI green. The script builds a clean clone for Linux, tries it on a spare port of the server with a copy of the database, and only then backs up and replaces the live version. `.env` and `storage/` on the server are never replaced. If the site does not answer afterwards, the previous version comes back; the last five backups stay in `/var/backups/saola-docs`.
