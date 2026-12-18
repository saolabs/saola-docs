---
title: Authentication
description: Cookie + CSRF authentication for web SSR and Bearer Sanctum tokens for packaged desktop and native apps.
---

# Authentication

Saola handles authentication seamlessly across web browsers and packaged apps without requiring separate auth logic in your `.sao` views.

## Dual authentication modes

| Mode | Where it runs | Transport |
|---|---|---|
| `cookie` | Browser SSR + SPA (`saola:build web`) | HTTP-only session cookie + CSRF token (`X-CSRF-TOKEN`) |
| `bearer` | Packaged `sao-dist`, Tauri, Electron, SwiftUI, Compose | Access token + refresh token sent in `Authorization: Bearer ...` |

- **Never embed tokens in SSR HTML**: SSR responses keep `auth.mode: "cookie"` and omit raw tokens from `APP_CONFIGS`.
- **Automatic dist switch**: `sao-dist` configures packaged bundles to `auth.mode: "bearer"` automatically.

## Sanctum & refresh tokens in `saola-kit`

Enable the `tokens` feature on `saola-kit` in `Cargo.toml`:

```toml
saola-kit = { version = "0.6.1", features = ["page", "tokens"] }
```

`saola-kit` issues short-lived Sanctum access tokens paired with rotating refresh tokens, validates token abilities, and detects token replay attempts.

## Client usage (`App.Auth`)

Check the active session or sign out uniformly across Web, Desktop and Native:

```ts
if (App.Auth.isAuthenticated()) {
    const user = App.Auth.user()
}

await App.Auth.logout()
```

On iOS, macOS, and Windows/Linux desktop, `saola-native` stores Bearer tokens inside the OS Keychain / Credential Manager, isolated per app bundle ID (`sao.config.json` `apps.<name>.id`).

### Next steps

Deploy your web context to production in [Web](web).
