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

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    create_personal_access_tokens_table(tx).await
}
```

The table links a token to a user by uuid, so `users.id` must be a uuid. In a handler, `current_access_token()` gives the token of the request and `require_ability("posts:write")` refuses one that lacks the ability.

## 2. Write the sign-in routes

Saola gives you the token store and the client; the routes are yours. The website calls the addresses that `web_state` below hands it. Apps expect these:

| Route | Name | Called by | Answers with |
|---|---|---|---|
| `GET /api/auth/session` | `api.auth.session` | Every app | Who is signed in |
| `POST /api/auth/token` | `api.auth.token.issue` | Every app | The signed-in user and a pair of tokens |
| `POST /api/auth/refresh` | `api.auth.token.refresh` | Every app | A new pair |
| `POST /api/auth/logout` | `api.auth.token.logout` | Tauri, Electron | Nothing; the login on that device ends |
| `DELETE /api/auth/token` | `api.auth.token.revoke` | iOS, Android | The same |

Tauri and Electron apps go by the address, and `auth.endpoints` in [sao.config.json](configuration) can change it. iOS and Android apps go by the name, so keep the names as they are.

One module can serve both. Create `src/modules/sign_in.rs`, first the website:

```rust
use laravel::auth::{Auth, Authenticate, Authenticated};
use laravel::hash::Password;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use saola_kit::context::ContextRoutes;
use saola_kit::envelope::{
    AuthClientConfig, AuthEndpoints, AuthState, ClientAuthProjection, ClientAuthUser,
};
use saola_kit::module::SaolaModule;
use saola_kit::tokens::{Rotation, SanctumGuard, TokenPair, TokenStore, current_access_token};
use serde_json::{Value, json};

use crate::models::User;

pub struct SignIn;

impl SaolaModule for SignIn {
    fn name(&self) -> &'static str {
        "sign-in"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        // The website: session cookie.
        if ctx.is("web") {
            ctx.get("/auth/session", web_session).name("auth.session");
            ctx.post("/auth/login", web_login).name("auth.login");
            ctx.post("/auth/logout", web_logout).name("auth.logout");
        }
        // Apps: access token and refresh token.
        if ctx.is("api") {
            ctx.post("/auth/token", issue).name("auth.token.issue");
            ctx.post("/auth/refresh", refresh).name("auth.token.refresh");
            ctx.get("/auth/session", session)
                .name("auth.session")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.post("/auth/logout", revoke)
                .name("auth.token.logout")
                .middleware(Authenticate::via::<TokenGuard>());
            ctx.delete("/auth/token", revoke)
                .name("auth.token.revoke")
                .middleware(Authenticate::via::<TokenGuard>());
        }
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    /// Sent by apps: names the login so the person can end one device.
    #[validate(max_length(100))]
    device_name: Option<String>,
}

/// The public fields the browser and the apps see as `App.Auth.user()`.
fn projection(user: Option<&User>) -> ClientAuthProjection {
    match user {
        Some(user) => ClientAuthProjection::authenticated(
            "web",
            ClientAuthUser::new(json!(user.id)).with_field("name", user.name.clone()),
        ),
        None => ClientAuthProjection::guest("web"),
    }
}

/// Counts wrong passwords per email and address: five a minute.
async fn check_password(form: &ValidRequest<Credentials>) -> laravel::Result<User> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", form.email, form.request().ip());
    rate_limit::check(&key, limit).await??;

    let user = User::first_where(User::email.eq(form.email.as_str())).await?;
    let matches = match &user {
        Some(user) => laravel::hash::check(form.password.as_str(), &user.password).await,
        None => {
            // Same work for an unknown email, so the time taken does not tell which emails exist.
            let _ = laravel::hash::make(form.password.as_str()).await;
            false
        }
    };
    let Some(user) = user.filter(|_| matches) else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };
    rate_limit::clear(&key).await?;
    Ok(user)
}

/// What `SaolaPage::auth_state` and the three web routes send to the browser.
pub fn web_state(request: &Request, user: Option<&User>) -> AuthState {
    let endpoints = AuthEndpoints {
        session: "/auth/session".into(),
        login: Some("/auth/login".into()),
        logout: "/auth/logout".into(),
    };
    let token = request.session().ok().map(|session| session.token());
    AuthState {
        auth: projection(user),
        auth_client: AuthClientConfig::new("web", token, endpoints),
    }
}

async fn web_session(auth: Auth<User>, request: Request) -> laravel::Result<Json<AuthState>> {
    Ok(Json(web_state(&request, auth.user().await?.as_ref())))
}

async fn web_login(
    auth: Auth<User>,
    form: ValidRequest<Credentials>,
) -> laravel::Result<Json<AuthState>> {
    let user = check_password(&form).await?;
    auth.login(&user).await?;
    Ok(Json(web_state(form.request(), Some(&user))))
}

async fn web_logout(auth: Auth<User>, request: Request) -> laravel::Result<Json<AuthState>> {
    auth.logout().await?;
    Ok(Json(web_state(&request, None)))
}
```

`web_state` also sends the session's token: `@saolabs/client` 1.22.0 refuses to sign in without one, although the server does not check it.

Then the apps, in the same file:

```rust
const ACCESS_SECS: i64 = 15 * 60;
const REFRESH_SECS: i64 = 30 * 86400;
const ABILITIES: &[&str] = &["app"];

pub type TokenGuard = SanctumGuard<User>;

pub fn guard() -> TokenGuard {
    SanctumGuard::<User>::new(|id| async move { User::find(id).await }).with_tokenable_type("User")
}

#[laravel::input]
#[validate(anyone)]
pub struct Refresh {
    #[validate(required, max_length(200))]
    refresh_token: String,
}

fn signed_in(pair: &TokenPair, user: &User) -> Json<Value> {
    Json(json!({
        "token": pair.access_token,
        "expires_in": pair.expires_in,
        "refresh_token": pair.refresh_token,
        "auth": projection(Some(user)),
    }))
}

async fn issue(form: ValidRequest<Credentials>) -> laravel::Result<Json<Value>> {
    let user = check_password(&form).await?;
    let device = form.device_name.as_deref().unwrap_or("app");
    let pair = TokenStore::issue_pair(
        "User",
        user.id,
        device,
        ABILITIES,
        ACCESS_SECS,
        REFRESH_SECS,
    )
    .await?;
    Ok(signed_in(&pair, &user))
}

async fn refresh(form: ValidRequest<Refresh>) -> laravel::Result<Response> {
    match TokenStore::rotate(
        "User",
        &form.refresh_token,
        ABILITIES,
        ACCESS_SECS,
        REFRESH_SECS,
    )
    .await?
    {
        Rotation::Rotated { pair, tokenable_id } => {
            let user = User::find(tokenable_id).await?.or_abort(401)?;
            Ok(signed_in(&pair, &user).into_response())
        }
        // Two requests of one app raced: it asks again with its newest token.
        Rotation::Concurrent => Ok(StatusCode::CONFLICT.into_response()),
        Rotation::Invalid | Rotation::Reuse => Ok(StatusCode::UNAUTHORIZED.into_response()),
    }
}

async fn session(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({ "auth": projection(Some(&user)) }))
}

async fn revoke() -> laravel::Result<StatusCode> {
    if let Some(token) = current_access_token() {
        TokenStore::revoke_family(&token.tokenable_type, token.tokenable_id, &token.name).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
```

A refresh token works once. If it comes back within ten seconds, two requests of one app raced and the answer is `409`: a Tauri or Electron app asks again with its newest token. Later than that, someone holds a copy: the login on that device ends and the answer is `401`.

Register both in the project:

```rust
// src/saola.rs
.with_module(crate::modules::sign_in::SignIn)
```

```rust
// src/app.rs
.with_services(|app| {
    app.instance(crate::modules::sign_in::guard());
})
```

Run `TokenStore::prune_expired()` once a day to clear old rows.

### Protect your other `api` routes

A route that only apps call takes `.middleware(Authenticate::via::<TokenGuard>())`.

When a view runs on the website and in the apps, both call the same `href('api.…')`, and the website sends a session cookie instead of a token. Give the context a session with `json_only()`, in place of `with_target(ContextTarget::Api)`:

```rust
.with_context(ContextSpec::new("api").with_prefix("/api").json_only())
```

Then accept either one:

```rust
ctx.get("/todos", index)
    .name("todos.index")
    .middleware(Authenticate::via::<TokenGuard>().or_session());
```

- `or_session()` needs that session: on a context that keeps `ContextTarget::Api`, every such request ends in a `500`.
- `SameOrigin` then covers these routes too. Name the pages of your Tauri or Electron app, or their writes get a `403`: `SameOrigin::new().trust(["tauri://localhost", "http://tauri.localhost", "app://saola"])`.

## 3. Pass Auth state to `SaolaPage`

In Rust handlers, attach `.auth_state(...)` so the client knows the signed-in user on SSR and SPA navigation:

```rust
async fn dashboard(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let user = auth.user().await?;
    Ok(SaolaPage::new("web", "web.modules.dashboard.index", json!({}))
        .auth_state(web_state(&request, user.as_ref()))
        .respond(&request)
        .await)
}
```

A page without it tells the client that the visitor is a guest.

## 4. Using `@useAuth` and `App.Auth`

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

## 5. Sign in with Google in an app

Google refuses sign-in inside a web view, so an app opens the page in the person's own browser and gets the result back:

```ts
async function signInWithGoogle(): Promise<void> {
    const done = await App.Auth.oauth('web.auth.google.redirect', 'api.auth.google.ticket', 'myapp')
    if (done) go('app.home')
}
```

1. The first argument is the route that starts the sign-in. It opens in the browser.
2. When the person has signed in, your server redirects the browser to `myapp://auth?ticket=...`. The ticket works once and expires within minutes.
3. The client posts the ticket to the second route, which answers like your login endpoint: `{ token, expires_in, refresh_token, auth }`.

The third argument is the app's URL scheme: its name in lower case, letters and digits only. The result is `false` when the person did not come back within ten minutes.

A Tauri app also adds a secret `state` to the start address and sends it again with the ticket. Store it with the ticket, refuse a ticket whose `state` differs, and never put it in the address you redirect to. SwiftUI and Compose apps send only the ticket and keep a cookie session.

`App.Auth.canOauth` tells a view whether to use this. It is true in a Tauri app with `saola-tauri` 0.2 and `@saolabs/client` 1.20. On the website it is false: use a plain link to the start route. SwiftUI and Compose do not have `canOauth`, so call `oauth` directly in the [`.native.sao` view](native-bridges).

## 6. Token refresh & Session race guard

Across Tauri, Electron, SwiftUI, and Jetpack Compose:
1. **Boot restore (`Auth.restore()`)**: Reads the token pair from OS secure storage (Keychain on Apple, Android Keystore AES-GCM on Android, `saola-tauri` keychain on Tauri).
2. **Proactive rotation**: If the access token is within `30s` of expiry, the client rotates via `/api/auth/refresh` before dispatching requests. On `401`, it retries once; if refresh is rejected, tokens are cleared back to `guest`.
3. **Session race guard (`auth.revision`)**: Each request snapshots `auth.revision` before dispatch and only syncs `response.auth` if it came from `apiURL` and no `login`/`logout` occurred in-flight.
