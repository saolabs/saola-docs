---
title: Testing
description: Writing Rust SSR integration tests, checking views with saola check, and verifying web and native builds together.
---

# Testing

Saola applications can be tested end-to-end across three layers: Rust HTTP/SSR integration tests, view and native code checks, and UI library parity checks.

## Step 1: Rust HTTP & SSR integration tests

Use `laravel::testing::prelude::*` in `tests/` to test SSR HTML, JSON envelopes, i18n routes, `404` behavior, and API endpoints without booting a TCP server:

```rust
use laravel::testing::prelude::*;

#[laravel::test]
async fn home_renders_in_every_language(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("One view. Every screen.");
    app.get("/vi")
        .await
        .assert_ok()
        .assert_see("Một view. Mọi màn hình.");
}

#[laravel::test]
async fn spa_requests_receive_json_envelope(app: Application) {
    app.get("/docs/introduction")
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_see("\"view\":\"web.modules.docs.show\"");
}
```

Run all Rust unit and integration tests:

```bash
cargo test
```

## Step 2: Check views and native code without Xcode or Gradle

Before committing `.sao`, TypeScript or CSS edits, run:

```bash
saola check
saola compile --check
saola build main:ios --codegen-only
saola build main:android --codegen-only
```

- `saola check` reports syntax, DOM and type problems.
- `saola compile --check` fails when the committed web output no longer matches the sources. It needs `serverViews` in `sao.config.json`.
- `--codegen-only` generates the SwiftUI or Compose code and stops before the platform build. It prints every CSS property, selector or block the compiler cannot translate.

The native commands must end with `0 view chưa hỗ trợ` (0 unsupported views).

## Step 3: Verify `saola-ui` and `saola-native` parity

When modifying components in `saola-ui` or native runtime bridges in `saola-native`:

```bash
# Check token and 4-target manifest sync in saola-ui
(cd saola-ui && cargo run --manifest-path xtask/Cargo.toml -- check)
(cd saola-ui && cargo test --all-features)
(cd saola-ui && swift test)

# Run native runtime contract tests
(cd saola-native && cargo test)
(cd saola-native/swift && swift test)
```

## Step 4: Visual parity check

Build and launch the web server (`cargo run -- serve`) alongside a simulator/desktop build (`saola build main:macos` or `main:ios`), then compare layouts at desktop (`>= 900px`) and mobile (`390px`) widths.
