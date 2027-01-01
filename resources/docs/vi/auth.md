---
title: Xác thực
description: Phiên cookie kèm kiểm tra nguồn request cho Web SSR, Sanctum Bearer token cho Tauri/Electron/Native, đăng nhập Google trong app và API App.Auth.
---

# Xác thực

Saola tự động chuyển đổi cơ chế xác thực giữa **trình duyệt Web** và **ứng dụng đóng gói** mà không cần bạn viết logic rẽ nhánh trong view `.sao`.

## Hai chế độ xác thực

| Chế độ | Môi trường | Cơ chế truyền & lưu trữ |
|---|---|---|
| `cookie` | Web SSR + SPA (`saola build web`) | Session cookie `HttpOnly`; server từ chối request ghi do website khác gửi |
| `bearer` | Bản `saola dist`, Tauri, Electron, SwiftUI, Compose | `Authorization: Bearer <token>` + refresh token xoay vòng; lưu trong OS Keychain / Keystore / SafeStorage |

- **Không bao giờ nhúng token vào SSR HTML**: Phản hồi SSR luôn giữ `auth.mode: "cookie"` và không đưa access token vào `APP_CONFIGS`.
- **Tự động chuyển khi đóng gói**: bản build app tự bật `auth.mode: "bearer"`.

### Request ghi từ website khác (`SameOrigin`)

Saola không dùng token CSRF. `saola install` đặt `saola_kit::origin::SameOrigin` vào nhóm `web`. Lớp này đọc header `Sec-Fetch-Site` và `Origin` mà trình duyệt nào cũng gửi, rồi trả `403` khi một trang của website khác định ghi dữ liệu. App native và webhook không gửi hai header đó nên được đi qua, không cần khai ngoại lệ.

Ứng dụng tạo trước `saola-kit` 0.8.3 thì thêm vào `src/app.rs`:

```rust
.with_middleware(|middleware, _| {
    saola_kit::origin::SameOrigin::new().install(middleware);
})
```

Nếu một site hoặc app Tauri ở origin khác ghi vào route `web`, hãy khai tên origin đó: `SameOrigin::new().trust(["tauri://localhost"])`. View không đọc `meta[name="csrf-token"]` và không gửi `X-CSRF-TOKEN`.

## 1. Bật Sanctum Token Store trong `saola-kit`

Thêm feature `tokens` vào `Cargo.toml`:

```toml
saola-kit = { version = "0.9", features = ["page", "tokens"] }
```

Tạo bảng `personal_access_tokens` trong migration:

```rust
use laravel::db::Transaction;
use saola_kit::tokens::create_personal_access_tokens_table;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    create_personal_access_tokens_table(tx).await
}
```

Bảng này nối token với người dùng bằng uuid, nên `users.id` phải là uuid. Trong handler, `current_access_token()` trả về token của request và `require_ability("posts:write")` từ chối token thiếu quyền đó.

## 2. Viết các route đăng nhập

Saola lo phần kho token và phía client; route là của bạn. Website gọi những địa chỉ mà `web_state` bên dưới đưa cho nó. App thì cần các route sau:

| Route | Tên | Ai gọi | Trả về |
|---|---|---|---|
| `GET /api/auth/session` | `api.auth.session` | Mọi app | Ai đang đăng nhập |
| `POST /api/auth/token` | `api.auth.token.issue` | Mọi app | Người vừa đăng nhập và một cặp token |
| `POST /api/auth/refresh` | `api.auth.token.refresh` | Mọi app | Một cặp token mới |
| `POST /api/auth/logout` | `api.auth.token.logout` | Tauri, Electron | Không gì cả; lần đăng nhập trên thiết bị đó kết thúc |
| `DELETE /api/auth/token` | `api.auth.token.revoke` | iOS, Android | Như trên |

App Tauri và Electron gọi theo địa chỉ, đổi được bằng `auth.endpoints` trong [sao.config.json](configuration). App iOS và Android gọi theo tên, nên hãy giữ nguyên các tên này.

Một module phục vụ được cả hai. Tạo `src/modules/sign_in.rs`, phần cho website trước:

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

`web_state` gửi kèm token của phiên: `@saolabs/client` 1.22.0 không chịu đăng nhập khi thiếu giá trị này, dù server không kiểm tra nó.

Tiếp theo là phần cho app, trong cùng tệp:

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

Refresh token chỉ dùng được một lần. Nếu nó quay lại trong vòng mười giây thì đó là hai request của cùng một app chạy đua, server trả `409` và app Tauri hoặc Electron hỏi lại bằng token mới nhất. Muộn hơn thế nghĩa là có người giữ bản sao: lần đăng nhập trên thiết bị đó bị huỷ và server trả `401`.

Đăng ký cả hai vào dự án:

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

Mỗi ngày chạy `TokenStore::prune_expired()` một lần để dọn dòng cũ.

### Bảo vệ các route `api` khác

Route chỉ app gọi thì thêm `.middleware(Authenticate::via::<TokenGuard>())`.

Khi một view chạy cả trên website lẫn trong app, hai nơi gọi cùng `href('api.…')`, nhưng website gửi cookie phiên chứ không gửi token. Cho context đó có phiên bằng `json_only()`, thay cho `with_target(ContextTarget::Api)`:

```rust
.with_context(ContextSpec::new("api").with_prefix("/api").json_only())
```

Rồi nhận một trong hai:

```rust
ctx.get("/todos", index)
    .name("todos.index")
    .middleware(Authenticate::via::<TokenGuard>().or_session());
```

- `or_session()` cần phiên đó: context vẫn để `ContextTarget::Api` thì mọi request như vậy trả lỗi `500`.
- Khi đó `SameOrigin` canh cả các route này. Hãy khai trang của app Tauri hoặc Electron, nếu không thao tác ghi của chúng bị `403`: `SameOrigin::new().trust(["tauri://localhost", "http://tauri.localhost", "app://saola"])`.

## 3. Truyền trạng thái Auth xuống `SaolaPage`

Trong handler Rust, dùng `.auth_state(...)` để client biết người dùng hiện tại ngay lúc SSR và khi chuyển trang:

```rust
async fn dashboard(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let user = auth.user().await?;
    Ok(SaolaPage::new("web", "web.modules.dashboard.index", json!({}))
        .auth_state(web_state(&request, user.as_ref()))
        .respond(&request)
        .await)
}
```

Trang không gọi hàm này thì client coi người xem là khách.

## 4. Sử dụng trong view `.sao` và script (`@useAuth` & `App.Auth`)

Đặt `@useAuth` ở phần khai báo đầu tệp `.sao` nếu view cần phản ứng khi trạng thái đăng nhập đổi, hoặc gọi qua `App.Auth`:

```ts
if (App.Auth.check()) {
    const user = App.Auth.user()
    setGreeting(user?.name ?? '')
}

await App.Auth.signIn(email, password)   // server từ chối thì ném lỗi
await App.Auth.signOut()
```

Cần gửi trường khác ngoài email và mật khẩu thì dùng `App.Auth.client.login({ ... })`. `App.Auth.login(user)` và `App.Auth.logout()` không gọi server: chúng chỉ ghi nhận thay đổi mà mã của bạn đã tự làm xong.

## 5. Đăng nhập Google trong app

Google không cho đăng nhập trong WebView, nên app mở trang đăng nhập bằng trình duyệt của người dùng rồi nhận kết quả về:

```ts
async function signInWithGoogle(): Promise<void> {
    const done = await App.Auth.oauth('web.auth.google.redirect', 'api.auth.google.ticket', 'myapp')
    if (done) go('app.home')
}
```

1. Tham số đầu là route bắt đầu đăng nhập. Route này mở trong trình duyệt.
2. Đăng nhập xong, server chuyển hướng trình duyệt tới `myapp://auth?ticket=...`. Vé dùng được một lần và hết hạn sau vài phút.
3. Client gửi vé tới route thứ hai. Route này trả lời như endpoint đăng nhập: `{ token, expires_in, refresh_token, auth }`.

Tham số thứ ba là URL scheme của app: tên app viết thường, chỉ gồm chữ và số. Kết quả là `false` nếu người dùng không quay lại trong mười phút.

App Tauri còn thêm một chuỗi bí mật `state` vào địa chỉ bắt đầu và gửi lại cùng vé. Server lưu `state` kèm vé, từ chối vé có `state` khác, và không bao giờ đưa nó vào địa chỉ chuyển hướng. App SwiftUI và Compose chỉ gửi vé và giữ phiên cookie.

`App.Auth.canOauth` cho view biết có dùng được cách này không. Giá trị là true trong app Tauri có `saola-tauri` 0.2 và `@saolabs/client` 1.20. Trên website giá trị là false: hãy dùng liên kết thường tới route bắt đầu. SwiftUI và Compose không có `canOauth`, nên gọi thẳng `oauth` trong [view `.native.sao`](native-bridges).

## 6. Tự động gia hạn token & Chống xung đột phiên

Trên Tauri, Electron, SwiftUI và Jetpack Compose:
1. **Khôi phục lúc khởi động (`Auth.restore()`)**: Đọc cặp token từ kho bảo mật OS (Keychain trên Apple, Android Keystore AES-GCM trên Android, `saola-tauri` keychain trên Tauri).
2. **Xoay vòng chủ động**: Nếu access token còn dưới `30s` trước khi hết hạn, client tự gọi `/api/auth/refresh` trước khi gửi request. Gặp `401` thì thử refresh một lần; nếu bị từ chối thì xóa token về trạng thái khách (`guest`).
3. **Rào chắn phiên (`auth.revision`)**: Mỗi request chụp lại `auth.revision` trước khi gửi; chỉ đồng bộ `response.auth` nếu phản hồi đến từ đúng `apiURL` và không bị thao tác `login`/`logout` chen ngang lúc đang chờ mạng.
