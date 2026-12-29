---
title: CLI Reference
description: The saola command from end to end: checking, compiling, configuring, building and releasing, with every flag and environment variable.
---

# CLI Reference

One command, `saola`, covers the whole project. Run it from the project root, where `Cargo.toml` and `sao.config.json` live. It comes with `@saolabs/builder` 1.17 or newer:

```bash
npm install -g @saolabs/builder
saola --help
saola --version     # the builder and the compiler this project uses
```

The global command runs the version the project pins in `package.json`. Without a global install, use `./node_modules/.bin/saola` or an npm script. Do not use `npx saola`: the npm package named `saola` is not part of this project.

## Two kinds of commands

- `check`, `compile`, `dist`, `web` and `config` are tools of the builder.
- Every other name is a command of your application, provided by `saola-kit`: `saola build web` runs `cargo run -- saola:build web`. That long form always works, for example on a new project that has no npm packages yet.

> Keep the colon in `saola config:init` and `saola config:show`. With a space, `saola config init` is the builder's own tool for Laravel PHP projects: it does not write `serverViews` or `.env.production`, which a Rust project needs.

## Everyday commands

| Command | Purpose |
|---|---|
| `npm run dev` | Server, queue, `.sao` compiler and Vite together; saving a `.sao` file reloads the page |
| `saola check [path...]` | Syntax, web-only APIs and types of `.sao` and `.ts` files, with file, line and column |
| `saola compile [context]` | Compile views into `resources/views` and `resources/js/saola` |
| `saola build web` | Production build of the website |
| `saola dist [context]` | Package the views as static files, for a static site or an app |

### `saola check`

```bash
saola check                        # resources/saola, with types for app/ and _app/
saola check resources/saola/web    # only this folder, types included
```

| Flag | Effect |
|---|---|
| `--strict-portable` | Browser-only names (`document`, `window`...) become errors instead of warnings |
| `--all` | Also list old errors recorded in the baseline |
| `--update-baseline` | Rewrite `sao-check.baseline.json` after you fixed files |
| `--baseline=<file>` | Use another baseline file |

The type check needs `typescript` 5 or newer in the project. The command exits with an error when a new problem appears or when there was nothing to check.

### `saola compile`

| Flag | Effect |
|---|---|
| `--watch` | Compile again on every save (`npm run dev` already does this) |
| `--check` | Write nothing; fail when the committed output is older than its source. Use it in CI |

It compiles web views only. Code for native apps comes from `saola build <target> --codegen-only`.

### `saola dist`

Packages the views into a folder of plain files (HTML, JS, CSS) that needs no Rust server to open: a static website, or the interface inside a Tauri or Electron app. The files call your API over the network.

```bash
saola export-dist          # the route table, needed first
saola dist web             # build/web
saola dist web --static    # dist-static/web, with every page already rendered as HTML
saola dist --app main:desktop
```

For the desktop and mobile apps, `saola build main:desktop` runs both steps and then builds the installer, so you rarely call `saola dist` yourself. For a website rendered by the Rust server, use `saola build web` instead.

## Set up a project

### `saola install`

Scaffolds `src/saola.rs`, the initial contexts (`web`, `app`, `mobile`, `api`), starter `.sao` views, `resources/views/_system/app.html`, the browser entry `resources/js/web.ts` with `vite.saola.ts`, and the `SameOrigin` check. It removes the skeleton's `/` route. Existing files are never overwritten.

```bash
saola install
```

### `saola config:init`

Generates or resets `apps` and `defaults` in `sao.config.json` from a preset, adds `serverViews`, and creates `.env.production`:

```bash
saola config:init \
  --preset <default|native|unified|split-mobile|per-platform|multi-app> \
  [--name "App Title"] [--id com.acme.app] [--api-url URL] [--force]
```

| Preset | Contexts created | Target mapping |
|---|---|---|
| `native` | `web`, `app` | Web (SSR), macOS/iOS (SwiftUI), Android (Compose), desktop (native Rust) |
| `unified` | `web` | Web (SSR), Desktop (Tauri), Mobile (Tauri) all sharing `web` |
| `default` | `web`, `app` | Web (SSR), Desktop (`app` via Tauri), Mobile (`app` via Tauri) |
| `split-mobile` | `web`, `app`, `mobile` | Separate `mobile` context extending `app` |
| `per-platform` | `web`, `desktop`, `ios`, `android` | Dedicated context per platform |
| `multi-app` | `web`, `app`, `admin`, `admin_mobile` | Separate user and admin apps |

### Contexts, apps and targets

```bash
# Add a new context with standard directories
saola context:add admin --mode standalone --mkdir

# Add another app with its own bundle id
saola app:add admin --title "Acme Admin" --id com.acme.admin --context admin --guard admin

# Override a target on an app
saola app:target main ios --context web --engine swiftui
saola app:target main android --context web --engine compose

# Print the resolved table; --release shows the server each release will call
saola config:show
saola config:show --release
```

`config:show` also takes an app or a target (`main:ios`) and `--json`.

## Platforms and builds

| Command | Purpose |
|---|---|
| `saola add [targets...]` | Install packages and platform shells (`web`, `native`, `electron`, `ios`, `android`). Without a target it lists them; `--dry-run` shows the steps |
| `saola platform:init` | Create missing Xcode, Gradle and Electron project files; your edits are kept |
| `saola build [spec]` | Build `all`, `web`, `desktop`, `ios`, `android`, `macos`, `windows`, `linux`, or `<app>:<target>` |
| `saola dist --app <app>:<target>` | Only the static bundle of an app, without packaging |
| `saola export-dist` | Export routes and cross-context URLs to `storage/saola/dist-runtime.json`; `saola build` does it for you |
| `saola ci:init` | Generate a GitHub Actions workflow that builds the installers |
| `saola agents` | Install guides and skills for [AI coding agents](ai-agents) |

`saola add ios --engine swiftui` and `saola add android --engine compose` choose the native engine instead of Tauri.

### `saola build` flags

| Flag | Effect |
|---|---|
| `--release` | Release build; the server address comes from `.env.production` |
| `--codegen-only` | Emit `.swift`, `.kt` or the static bundle without running Xcode, Gradle or Tauri |
| `--no-installer` | Build the `.app` or binary without packaging `.dmg` or `.ipa` |
| `--device` | Compile iOS for a physical device instead of the Simulator; add `--release` to archive |
| `--platform <ios or macos>` | For a SwiftUI target: build for the iOS Simulator or for macOS |
| `--skip-export` | Reuse the existing `storage/saola/dist-runtime.json` |
| `--config <file>` | Use another configuration file |

## Environment variables

| Variable | Purpose |
|---|---|
| `SAOLA_DIST_API_URL` | Server address built into apps. Put the production one in `.env.production`; a value set in the shell or CI wins |
| `SAOLA_DIST_PRODUCTION_URL` | Address of the website, for links from an app or a static site to another context |
| `SAOLA_COMPILER` | Path to a specific `rust-saoc` |
| `SAOLA_NATIVE_DIR` | Path to a `saola-native` checkout for iOS, macOS and Android builds |

Signing variables are listed in [sao.config.json](configuration).

## Older names

`sao-check`, `sao-compile`, `sao-dist`, `sao-web` and `sao-config` are the same tools under their earlier names. They still work, so existing scripts keep running.
