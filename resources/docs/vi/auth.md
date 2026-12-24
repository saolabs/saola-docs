---
title: Xác thực
description: Cơ chế Cookie + CSRF cho Web SSR, Sanctum Bearer token cho Tauri/Electron/Native, migration token, bảo vệ chống race phiên và API App.Auth.
---

# Xác thực

Saola tự động chuyển đổi cơ chế xác thực giữa **trình duyệt Web** và **ứng dụng đóng gói** mà không cần bạn viết logic rẽ nhánh trong view `.sao`.

## Hai chế độ xác thực

| Chế độ | Môi trường | Cơ chế truyền & lưu trữ |
|---|---|---|
| `cookie` | Web SSR + SPA (`saola:build web`) | Session cookie `HttpOnly` + `X-CSRF-TOKEN` |
| `bearer` | Bản `sao-dist`, Tauri, Electron, SwiftUI, Compose | `Authorization: Bearer <token>` + refresh token xoay vòng; lưu trong OS Keychain / Keystore / SafeStorage |

- **Không bao giờ nhúng token vào SSR HTML**: Phản hồi SSR luôn giữ `auth.mode: "cookie"` và không đưa access token vào `APP_CONFIGS`.
- **Tự động chuyển khi đóng gói**: `sao-dist` và runtime native tự bật `auth.mode: "bearer"`.

## 1. Bật Sanctum Token Store trong `saola-kit`

Thêm feature `tokens` vào `Cargo.toml`:

```toml
saola-kit = { version = "0.8", features = ["page", "tokens"] }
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
if (App.Auth.isAuthenticated()) {
    const user = App.Auth.user()
    console.log(user?.name)
}

await App.Auth.login({ email, password })
await App.Auth.logout()
```

## 4. Tự động gia hạn token & Chống xung đột phiên

Trên Tauri, Electron, SwiftUI và Jetpack Compose:
1. **Khôi phục lúc khởi động (`Auth.restore()`)**: Đọc cặp token từ kho bảo mật OS (Keychain trên Apple, EncryptedSharedPreferences/Keystore trên Android, `saola-tauri` keychain trên Tauri).
2. **Xoay vòng chủ động**: Nếu access token còn dưới `30s` trước khi hết hạn, client tự gọi `/api/auth/refresh` trước khi gửi request. Gặp `401` thì thử refresh một lần; nếu bị từ chối thì xóa token về trạng thái khách (`guest`).
3. **Rào chắn phiên (`auth.revision`)**: Mỗi request chụp lại `auth.revision` trước khi gửi; chỉ đồng bộ `response.auth` nếu phản hồi đến từ đúng `apiURL` và không bị thao tác `login`/`logout` chen ngang lúc đang chờ mạng.
