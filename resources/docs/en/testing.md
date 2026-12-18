---
title: Testing
description: Writing Rust SSR integration tests, compiler parity tests, and verifying web and native builds together.
---

# Testing

Saola applications can be tested end-to-end across three layers: Rust HTTP/SSR integration tests, compiler native-build dry runs, and UI library parity checks.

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

## Step 2: Check native compilation without launching Xcode or Gradle

Before committing `.sao` or CSS edits, run `rust-saoc native-build` to catch unsupported CSS properties, cross-component selectors, or missing blocks in seconds:

```bash
rust-saoc native-build resources/saola/web/views \
  --out=/tmp/gen-swift \
  --runtime=storage/saola/dist-runtime.json \
  --context=web \
  --emit=swiftui \
  --css-dir=resources/saola/web/assets/css

rust-saoc native-build resources/saola/web/views \
  --out=/tmp/gen-compose \
  --runtime=storage/saola/dist-runtime.json \
  --context=web \
  --emit=compose \
  --css-dir=resources/saola/web/assets/css
```

Verify both commands end with `0 view chưa hỗ trợ` (`0 unsupported views`).

## Step 3: Verify `saola-ui` and `saola-native` parity

When modifying components in `saola-ui` or native runtime bridges in `saola-native`:

```bash
# Check token and 4-target manifest sync in saola-ui
(cd saola-ui && cargo run --manifest-path xtask/Cargo.toml -- check)
(cd saola-ui && cargo test --all-features)
(cd saola-ui/resources/swift && swift test)

# Run native runtime contract tests
(cd saola-native && cargo test)
(cd saola-native/swift && swift test)
```

## Step 4: Visual parity check

Build and launch the web server (`cargo run -- serve`) alongside a simulator/desktop build (`cargo run -- saola:build main:macos` or `main:ios`), then compare layouts at desktop (`>= 900px`) and mobile (`390px`) widths.
