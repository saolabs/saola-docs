---
title: Xác thực
description: Xác thực Cookie + CSRF cho web SSR và Bearer token Sanctum cho app desktop và native đóng gói.
---

# Xác thực

Saola tự động xử lý xác thực phù hợp cho cả trình duyệt web lẫn app đóng gói mà không cần viết nhánh riêng trong view `.sao`.

## Hai chế độ xác thực

| Chế độ | Môi trường chạy | Cơ chế truyền |
|---|---|---|
| `cookie` | Web SSR + SPA (`saola:build web`) | Session cookie HTTP-only + CSRF token (`X-CSRF-TOKEN`) |
| `bearer` | Bản `sao-dist`, Tauri, Electron, SwiftUI, Compose | Access token + refresh token qua header `Authorization: Bearer ...` |

- **Không bao giờ nhúng token vào SSR HTML**: phản hồi SSR giữ `auth.mode: "cookie"` và không đưa token vào `APP_CONFIGS`.
- **Tự động chuyển khi đóng gói**: `sao-dist` cấu hình gói đóng gói sang `auth.mode: "bearer"`.

## Sanctum & refresh token trong `saola-kit`

Bật feature `tokens` cho `saola-kit` trong `Cargo.toml`:

```toml
saola-kit = { version = "0.6.1", features = ["page", "tokens"] }
```

`saola-kit` phát hành cặp access token ngắn hạn và refresh token xoay vòng, kiểm tra quyền (abilities) và phát hiện dùng lại token cũ.

## Sử dụng trên client (`App.Auth`)

Kiểm tra phiên đăng nhập hoặc đăng xuất đồng nhất trên Web, Desktop và Native:

```ts
if (App.Auth.isAuthenticated()) {
    const user = App.Auth.user()
}

await App.Auth.logout()
```

Trên iOS, macOS và desktop Windows/Linux, `saola-native` lưu Bearer token trong Keychain / Credential Manager của hệ điều hành, tách biệt theo `apps.<name>.id` trong `sao.config.json`.

### Bước tiếp theo

Triển khai web lên môi trường chạy thật trong [Web](web).
