---
title: Authentication
description: Cookie + CSRF for SSR Web, Sanctum Bearer tokens for Tauri/Electron/Native, token migrations, session race guards, and the App.Auth API.
---

# Authentication

Saola switches authentication transport automatically between **Web SSR** and **packaged apps** so your `.sao` views stay identical.

## Two authentication modes

| Mode | Runtime | Transport & storage |
|---|---|---|
| `cookie` | Web SSR + SPA (`saola:build web`) | `HttpOnly` session cookie + `X-CSRF-TOKEN` |
| `bearer` | `sao-dist`, Tauri, Electron, SwiftUI, Compose | `Authorization: Bearer <token>` + rotating refresh token; stored in OS Keychain / Keystore / SafeStorage |

- **Never embed tokens in SSR HTML**: SSR responses keep `auth.mode: "cookie"` and never place access tokens inside `APP_CONFIGS`.
- **Automatic switch on packaging**: `sao-dist` and native runtimes automatically switch to `auth.mode: "bearer"`.

## 1. Enable Sanctum Token Store in `saola-kit`

Enable the `tokens` feature in `Cargo.toml`:

```toml
saola-kit = { version = "0.8", features = ["page", "tokens"] }
```

Create the `personal_access_tokens` table in a migration:

```rust
use laravel::db::Transaction;
use saola_kit::tokens::create_personal_access_tokens_table;

pub async fn up(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    create_personal_access_tokens_table(tx).await
}
```

`PersonalAccessToken` provides `token.can("posts:write")`, `token.abilities_list()`, and `token.is_expired()`.

## 2. Pass Auth state to `SaolaPage`

In Rust handlers, attach `.auth_state(...)` (or `.auth(...)`) so the client knows the signed-in user on SSR and SPA navigation:

```rust
Ok(SaolaPage::new("web", "web.modules.dashboard.index", json!({}))
    .auth_state(auth_state)
    .respond(&request)
    .await)
```

## 3. Using `@useAuth` and `App.Auth`

Add `@useAuth` in the top declarations of a `.sao` file when the view depends on auth state, or call `App.Auth` in TypeScript:

```ts
if (App.Auth.isAuthenticated()) {
    const user = App.Auth.user()
    console.log(user?.name)
}

await App.Auth.login({ email, password })
await App.Auth.logout()
```

## 4. Token refresh & Session race guard

Across Tauri, Electron, SwiftUI, and Jetpack Compose:
1. **Boot restore (`Auth.restore()`)**: Reads the token pair from OS secure storage (Keychain on Apple, EncryptedSharedPreferences/Keystore on Android, `saola-tauri` keychain on Tauri).
2. **Proactive rotation**: If the access token is within `30s` of expiry, the client rotates via `/api/auth/refresh` before dispatching requests. On `401`, it retries once; if refresh is rejected, tokens are cleared back to `guest`.
3. **Session race guard (`auth.revision`)**: Each request snapshots `auth.revision` before dispatch and only syncs `response.auth` if it came from `apiURL` and no `login`/`logout` occurred in-flight.
