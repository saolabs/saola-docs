---
title: Desktop
description: Đóng gói bất kỳ context Saola nào thành ứng dụng desktop Tauri (mặc định), Electron hoặc Rust native với Keychain OS và CORS chuẩn.
---

# Desktop

Saola cho phép đóng gói bất kỳ context `.sao` nào thành ứng dụng desktop dùng **Tauri** (mặc định), **Electron** hoặc **Rust desktop** (`native`), tái sử dụng nguyên bộ CSS, router và dịch vụ `App.*`. Với Tauri và Electron, bạn **không cần cài `saola-ui`** nếu đã dùng HTML/CSS/Tailwind.

## 1. Cấu hình desktop trong `sao.config.json`

```json
{
  "apps": {
    "main": {
      "name": "Saola",
      "id": "org.saolabs.docs",
      "context": "web",
      "targets": {
        "desktop": {
          "context": "web",
          "engine": "tauri"
        }
      }
    }
  }
}
```

Đổi sang Electron bất cứ lúc nào:

```bash
cargo run -- saola:app:target main desktop --engine electron
```

## 2. Cài đặt shell & Keychain OS

- **Dùng Tauri (mặc định)**:
  ```bash
  cargo run -- saola:add web native
  ```
  Lệnh tự cài `@tauri-apps/cli`, chạy `tauri init` vào `platforms/tauri/src-tauri`, thêm crate `saola-tauri` và đăng ký `saola_tauri::{secure_get, secure_set, secure_delete}` trong `platforms/tauri/src-tauri/src/lib.rs` để lưu Bearer token vào Keychain / Credential Manager của OS.
- **Dùng Electron**:
  ```bash
  cargo run -- saola:add web electron
  ```
  Tạo `platforms/electron/` kèm `main.mjs`, `package.json` và `@saolabs/electron`.

## 3. Cấu hình CORS trên server API

App desktop chạy từ origin riêng nên server API cần cho phép các origin sau trong `src/config/cors.rs`:

| Engine | Origin trên Desktop |
|---|---|
| **Tauri** (macOS / Linux) | `tauri://localhost` |
| **Tauri** (Windows) | `http://tauri.localhost` |
| **Electron** | `app://saola` |

## 4. Chạy thử lúc phát triển & Build phát hành

### Chế độ phát triển (`tauri dev`)

```bash
cargo run -q -- saola:export-dist
npx sao-dist --app main:desktop --mode app
cd platforms/tauri && npx tauri dev
```

### Build bộ cài phát hành (`.dmg`, `.msi`, `.AppImage`)

```bash
SAOLA_DIST_API_URL=https://api.example.com cargo run -- saola:build desktop --release
```

`sao-dist` tự động chuyển router sang chế độ hash/file tĩnh, gắn `apiUrl` từ `SAOLA_DIST_API_URL` vào `App.Http`, và chuyển `App.Auth` sang Bearer token.
