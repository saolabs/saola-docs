---
title: Desktop
description: Đóng gói bất kỳ context Saola nào thành ứng dụng desktop Tauri hoặc Electron bằng sao-dist.
---

# Desktop

Saola cho phép đóng gói bất kỳ context `.sao` nào thành ứng dụng desktop dùng **Tauri** (mặc định) hoặc **Electron**, tái sử dụng nguyên bộ stylesheet, router và dịch vụ `App.*`.

## Cấu hình desktop trong `sao.config.json`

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

Bạn cũng có thể chuyển sang Electron bằng `saola:app:target main desktop --engine electron`.

## Chạy thử trong lúc phát triển

1. Xuất bảng route runtime và đóng gói tài nguyên bằng `sao-dist`:
   ```bash
   cargo run -q -- saola:export-dist
   npx sao-dist --app main:desktop --mode app
   ```
2. Khởi chạy chế độ phát triển của Tauri:
   ```bash
   cd platforms/tauri && npx tauri dev
   ```

## Build bộ cài phát hành

Chạy một lệnh duy nhất từ thư mục gốc dự án:

```bash
SAOLA_DIST_API_URL=https://api.example.com cargo run -- saola:build desktop --release
```

`sao-dist` tự động chuyển router client sang chế độ hash (hoặc tệp tĩnh), trỏ `App.Http` về `SAOLA_DIST_API_URL` và chuyển `App.Auth` sang Bearer token.

### Bước tiếp theo

Biên dịch thẳng ra SwiftUI và Jetpack Compose không qua WebView trong [App Native](native).
