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

pub async fn up(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    create_personal_access_tokens_table(tx).await
}
```

`PersonalAccessToken` hỗ trợ kiểm tra quyền (`token.can("posts:write")`), danh sách quyền (`token.abilities_list()`) và hết hạn (`token.is_expired()`).

## 2. Truyền trạng thái Auth xuống `SaolaPage`

Trong handler Rust, dùng `.auth_state(...)` (hoặc `.auth(...)`) để client biết người dùng hiện tại ngay lúc SSR và khi chuyển trang:

```rust
Ok(SaolaPage::new("web", "web.modules.dashboard.index", json!({}))
    .auth_state(auth_state)
    .respond(&request)
    .await)
```

## 3. Sử dụng trong view `.sao` và script (`@useAuth` & `App.Auth`)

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

## 4. Đăng nhập Google trong app

Google không cho đăng nhập trong WebView, nên app mở trang đăng nhập bằng trình duyệt của người dùng rồi nhận kết quả về:

```ts
async function signInWithGoogle(): Promise<void> {
    const done = await App.Auth.oauth('web.auth.google.redirect', 'api.auth.google.ticket', 'myapp')
    if (done) App.Router.go('app.home')
}
```

1. Tham số đầu là route bắt đầu đăng nhập. Route này mở trong trình duyệt.
2. Đăng nhập xong, server chuyển hướng trình duyệt tới `myapp://auth?ticket=...`. Vé dùng được một lần và hết hạn sau vài phút.
3. Client gửi vé tới route thứ hai. Route này trả lời như endpoint đăng nhập: `{ token, expires_in, refresh_token, auth }`.

Tham số thứ ba là URL scheme của app: tên app viết thường, chỉ gồm chữ và số. Kết quả là `false` nếu người dùng không quay lại trong mười phút.

App Tauri còn thêm một chuỗi bí mật `state` vào địa chỉ bắt đầu và gửi lại cùng vé. Server lưu `state` kèm vé, từ chối vé có `state` khác, và không bao giờ đưa nó vào địa chỉ chuyển hướng. App SwiftUI và Compose chỉ gửi vé và giữ phiên cookie.

`App.Auth.canOauth` cho view biết có dùng được cách này không. Giá trị là true trong app Tauri có `saola-tauri` 0.2 và `@saolabs/client` 1.20. Trên website giá trị là false: hãy dùng liên kết thường tới route bắt đầu. SwiftUI và Compose không có `canOauth`, nên gọi thẳng `oauth` trong [view `.native.sao`](native-bridges).

## 5. Tự động gia hạn token & Chống xung đột phiên

Trên Tauri, Electron, SwiftUI và Jetpack Compose:
1. **Khôi phục lúc khởi động (`Auth.restore()`)**: Đọc cặp token từ kho bảo mật OS (Keychain trên Apple, EncryptedSharedPreferences/Keystore trên Android, `saola-tauri` keychain trên Tauri).
2. **Xoay vòng chủ động**: Nếu access token còn dưới `30s` trước khi hết hạn, client tự gọi `/api/auth/refresh` trước khi gửi request. Gặp `401` thì thử refresh một lần; nếu bị từ chối thì xóa token về trạng thái khách (`guest`).
3. **Rào chắn phiên (`auth.revision`)**: Mỗi request chụp lại `auth.revision` trước khi gửi; chỉ đồng bộ `response.auth` nếu phản hồi đến từ đúng `apiURL` và không bị thao tác `login`/`logout` chen ngang lúc đang chờ mạng.
