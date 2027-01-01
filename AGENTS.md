# Laravel for Rust Application

Saola docs site and app: Laravel for Rust + Saola Kit, views in `.sao` (no Inertia/React). Read `README.md` first.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/saola.rs` — Saola contexts, modules and language catalogs.
- `src/modules/` — `home` (home, robots, sitemap), `docs` (Markdown pages), `ui` (`/ui` catalog; `build.rs` fills props, events and slots from the installed `saola-ui`, never copy them by hand) and `examples`; `LOCALES` in `mod.rs`.
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Database migrations.
- `resources/saola/<context>/views/` — `.sao` views; `resources/views/_system/app.html` — HTML shell + SEO head.
- `resources/docs/<locale>/*.md`, `resources/docs/nav.json` — docs content; `lang/<locale>/<context>.json` — UI texts of that context (`<context>.*`).
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test --test <file>`, several `--test` in one command, one case with `cargo test --test <file> <case>`. `cargo test <name>` builds all 3 test files before filtering
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Build views (SSR templates + client bundle): `npm run build` (`saola build web`)
- Check `.sao` and TypeScript: `saola check`
- Packaged desktop app: `npm run dist:app`, `npm run desktop`

## Working rhythm (mandatory)

Do not edit one detail, build, test and repeat. Full rules: `../saola-kit/.agents/saola/delivery.md`, section "Work in batches".

- Write a whole feature, or all the fixes of a request, tests included; until then the only compile step is `cargo check`.
- Then `cargo check --tests --message-format=short`, fixing every error of a run before the next one; then, once, `cargo fmt`, `cargo clippy --all-targets`, `saola check` and `npm run build` when views changed, and the test files of the batch in one command.
- Read all failures, fix them together, rerun only the files that failed. After two failed fixes of the same problem, stop editing and investigate.
- Run the whole suite once, at the end, and only when shared code changed (`src/app.rs`, middleware, config, migrations, shared models, dependencies).

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.

## Saola rules

- `.sao` views never hard-code internal URLs: use `href(__site.rp + '<route>', params)` (`__site.rp` is `''` or `'vi.'`). Links that change language carry `data-nav="false"` (full reload so the language catalog changes).
- Every route outside `api` has a name. Each page route is registered once per locale in `LOCALES` (`/…` and `/vi/…`, names `x` and `vi.x`).
- Page views start with `@await`, declare inputs with `@props`, and set `@section('meta:title' | 'meta:description' | 'meta:canonical')`.
- UI texts live in the project's root `lang/`, one file per context: `lang/<locale>/<context>.json`, keys `<context>.*` (`trans('web.nav.docs')`). No `lang/` inside `resources/saola/`, no shared `site.*` keys.
- One layout (`layouts/site.sao`) for every screen and platform: saola-ui `Scaffold` with the website `header` from 900px and `topBar` + `bottomBar` below. No `*.native.sao` layout.
- The language picker is a dropdown (`Menu caret` + `MenuItem href selected`), never a row of `EN | VI` links: see `../docs/UI_DESIGN_RULES.md`.
- Do not edit `platforms/*/generated/`, `resources/views/{web,app,mobile}/` or `public/saola/`: they are compiled.
