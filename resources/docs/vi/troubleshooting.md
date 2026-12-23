---
title: Xử lý sự cố
description: Những lỗi hay gặp khi cài đặt, biên dịch và đóng gói ứng dụng Saola, cách nhận ra và khắc phục.
---

# Xử lý sự cố

## Lỗi biên dịch trong `laravel-rust-database`

Dự án kéo hai phiên bản `laravel-rust`. `saola-kit` 0.8 cần `laravel-rust` 0.4: trong `Cargo.toml` đặt `laravel-rust` là `version = "0.4"` và `saola-kit` là `version = "0.8"` (`saola-permission`, `saola-admin` là `"0.4"` nếu có dùng). Kiểm tra bằng:

```bash
cargo tree -d
```

## Trang hiện chữ nhưng bấm không có gì

Xem mã nguồn trang: nếu không có thẻ `<script type="module">` thì view được biên dịch mà chưa bọc layout gốc `_system.app`, thường do `rust-saoc` cũ trên PATH. `rust-saoc --version` phải in ra số phiên bản.

```bash
cargo install saola-compiler --force
```

Sau đó build lại: `cargo run -- saola:build web`.

## Khởi động lỗi `cache store ... isn't defined`

Kho cache trong bộ nhớ tên là `memory`, không phải `array`.

## Route ngoài `api` thiếu tên

Thông báo `Routes outside the api context must be named with .name(..)`: thêm `.name(...)` cho các route được liệt kê.

## `href(«...»)` báo lỗi

| Thông báo | Cách sửa |
|---|---|
| `route not defined` | Sai tên, hoặc module chưa đăng ký ở context đó |
| `is ambiguous` | Dùng tên đầy đủ có context, vd `web.notes.index` |
| `Missing required parameter` | Truyền đủ tham số: `href(name, { id })` |

## Build bản dist bị từ chối vì đường dẫn viết cứng

Thay `href="/x"`, `navigate('/x')` bằng `href('<tên route>')`. Xem [URL & Route](url-and-routes).

## `saola:agents` báo `differs`

Một tệp hướng dẫn đã bị sửa hoặc thuộc phiên bản cũ. Đổi tên tệp đó, chạy lại, rồi so hai bản.

## App tĩnh (desktop, mobile) không tải được dữ liệu

Kiểm tra `apiUrl` là địa chỉ tuyệt đối và CORS của server cho phép origin của app: `tauri://localhost` (Windows: `http://tauri.localhost`), Electron `app://saola`.
