---
title: Authentication
description: Cookie sessions with same-origin checks for SSR Web, Sanctum Bearer tokens for Tauri/Electron/Native, Google sign-in in apps, and the App.Auth API.
---

# Authentication

Saola switches authentication transport automatically between **Web SSR** and **packaged apps** so your `.sao` views stay identical.

## Two authentication modes

| Mode | Runtime | Transport & storage |
|---|---|---|
| `cookie` | Web SSR + SPA (`saola build web`) | `HttpOnly` session cookie; the server refuses writes sent by other websites |
| `bearer` | `saola dist`, Tauri, Electron, SwiftUI, Compose | `Authorization: Bearer <token>` + rotating refresh token; stored in OS Keychain / Keystore / SafeStorage |

- **Never embed tokens in SSR HTML**: SSR responses keep `auth.mode: "cookie"` and never place access tokens inside `APP_CONFIGS`.
- **Automatic switch on packaging**: app builds automatically switch to `auth.mode: "bearer"`.

### Writes from other websites (`SameOrigin`)

Saola does not use CSRF tokens. `saola install` puts `saola_kit::origin::SameOrigin` in the `web` group. It reads the `Sec-Fetch-Site` and `Origin` headers, which every browser sends, and answers `403` when a page of another website tries to write. Native apps and webhooks send neither header and pass, so they need no exception.

In an app created before `saola-kit` 0.8.3, add it in `src/app.rs`:

```rust
.with_middleware(|middleware, _| {
    saola_kit::origin::SameOrigin::new().install(middleware);
})
```

If a site or a Tauri app on another origin writes to `web` routes, name it: `SameOrigin::new().trust(["tauri://localhost"])`. Do not read `meta[name="csrf-token"]` or send `X-CSRF-TOKEN` from your views.

## 1. Enable Sanctum Token Store in `saola-kit`

Enable the `tokens` feature in `Cargo.toml`:

```toml
saola-kit = { version = "0.9", features = ["page", "tokens"] }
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
if (App.Auth.check()) {
    const user = App.Auth.user()
    setGreeting(user?.name ?? '')
}

await App.Auth.signIn(email, password)   // throws when the server refuses
await App.Auth.signOut()
```

`App.Auth.client.login({ ... })` sends other fields than an email and a password. `App.Auth.login(user)` and `App.Auth.logout()` contact no server: they only record a change your own code has already made.

## 4. Sign in with Google in an app

Google refuses sign-in inside a web view, so an app opens the page in the person's own browser and gets the result back:

```ts
async function signInWithGoogle(): Promise<void> {
    const done = await App.Auth.oauth('web.auth.google.redirect', 'api.auth.google.ticket', 'myapp')
    if (done) App.Router.go('app.home')
}
```

1. The first argument is the route that starts the sign-in. It opens in the browser.
2. When the person has signed in, your server redirects the browser to `myapp://auth?ticket=...`. The ticket works once and expires within minutes.
3. The client posts the ticket to the second route, which answers like your login endpoint: `{ token, expires_in, refresh_token, auth }`.

The third argument is the app's URL scheme: its name in lower case, letters and digits only. The result is `false` when the person did not come back within ten minutes.

A Tauri app also adds a secret `state` to the start address and sends it again with the ticket. Store it with the ticket, refuse a ticket whose `state` differs, and never put it in the address you redirect to. SwiftUI and Compose apps send only the ticket and keep a cookie session.

`App.Auth.canOauth` tells a view whether to use this. It is true in a Tauri app with `saola-tauri` 0.2 and `@saolabs/client` 1.20. On the website it is false: use a plain link to the start route. SwiftUI and Compose do not have `canOauth`, so call `oauth` directly in the [`.native.sao` view](native-bridges).

## 5. Token refresh & Session race guard

Across Tauri, Electron, SwiftUI, and Jetpack Compose:
1. **Boot restore (`Auth.restore()`)**: Reads the token pair from OS secure storage (Keychain on Apple, EncryptedSharedPreferences/Keystore on Android, `saola-tauri` keychain on Tauri).
2. **Proactive rotation**: If the access token is within `30s` of expiry, the client rotates via `/api/auth/refresh` before dispatching requests. On `401`, it retries once; if refresh is rejected, tokens are cleared back to `guest`.
3. **Session race guard (`auth.revision`)**: Each request snapshots `auth.revision` before dispatch and only syncs `response.auth` if it came from `apiURL` and no `login`/`logout` occurred in-flight.
