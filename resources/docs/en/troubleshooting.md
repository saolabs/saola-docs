---
title: Troubleshooting
description: Common failures when installing, compiling and packaging a Saola app, how to recognise them and what to do.
---

# Troubleshooting

## Compile errors in `laravel-rust-database`

The project pulls two `laravel-rust` versions. `saola-kit` 0.8 needs `laravel-rust` 0.4: in `Cargo.toml` set `laravel-rust` to `version = "0.4"` and `saola-kit` to `version = "0.8"` (`saola-permission` and `saola-admin` to `"0.4"` if you use them). Check with:

```bash
cargo tree -d
```

## The page shows text but nothing responds

View the page source: without a `<script type="module">` tag the view was compiled without the `_system.app` shell, usually because of an old `rust-saoc` on PATH. `rust-saoc --version` must print a version.

```bash
cargo install saola-compiler --force
```

Then rebuild: `cargo run -- saola:build web`.

## Boot fails with `cache store ... isn't defined`

The in-memory cache store is called `memory`, not `array`.

## A route outside `api` has no name

`Routes outside the api context must be named with .name(..)`: add `.name(...)` to the listed routes.

## `href(«...»)` errors

| Message | Fix |
|---|---|
| `route not defined` | Wrong name, or the module is not registered in that context |
| `is ambiguous` | Use the full name with its context, such as `web.notes.index` |
| `Missing required parameter` | Pass it: `href(name, { id })` |

## The dist build refuses a hard-coded path

Replace `href="/x"` or `navigate('/x')` with `href('<route name>')`. See [URLs & Routes](url-and-routes).

## `saola:agents` says `differs`

A guide was edited or comes from an older release. Rename it, rerun, then compare the two.

## A static app (desktop, mobile) loads no data

Check that `apiUrl` is absolute and the server's CORS allows the app origin: `tauri://localhost` (Windows: `http://tauri.localhost`), Electron `app://saola`.
