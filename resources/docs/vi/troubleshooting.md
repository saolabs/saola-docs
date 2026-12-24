---
title: Xử lý sự cố
description: Tổng hợp các lỗi thường gặp khi cài đặt, biên dịch .sao, hydrate, cache CSS/JS, CORS và đóng gói app Saola cùng cách khắc phục nhanh.
---

# Xử lý sự cố

## 1. Lỗi biên dịch trong `laravel-rust-database` hoặc lệch phiên bản `saola-ui`

Nếu dự án kéo hai phiên bản `laravel-rust` hoặc lệch phiên bản `saola-ui` cục bộ, kiểm tra bằng:

```bash
cargo tree -d
```

Đảm bảo `Cargo.toml` khớp phiên bản hệ sinh thái (ví dụ `laravel-rust = "0.4"`, `saola-kit = "0.8"`, `saola-ui = "0.3"` khi trỏ `../saola-ui`).

## 2. Giao diện vỡ layout hoặc bấm không phản hồi sau khi deploy

- **Thiếu cache-busting**: Nếu vừa deploy bản build mới mà trình duyệt vẫn giữ `web.css`/`web.js` cũ, JS cũ sẽ hydrate sai marker lên HTML SSR mới. Hãy gắn `?v=...` vào `<link>` và `<script>` trong `resources/views/_system/app.html`.
- **View chưa bọc `_system/app.html`**: Kiểm tra mã nguồn HTML trang; nếu thiếu `<script type="module">`, thường do `rust-saoc` trên `PATH` quá cũ. Cập nhật rồi build lại:
  ```bash
  cargo install saola-compiler --force
  cargo run -- saola:build web
  ```

## 3. Lỗi `rust-saoc lint` báo dùng `window`, `document`, `fetch`

Mã dùng chung trong `.sao` không được đụng DOM hay biến toàn cục trình duyệt vì còn biên dịch sang SwiftUI/Compose. Hãy:
- Dùng `@state` / `@bind` thay cho thao tác DOM trực tiếp.
- Dùng `App.Http` thay `fetch`, `App.Router` thay `window.location`, `App.Storage` thay `localStorage`.
- Tách logic chỉ dành cho trình duyệt sang tệp `*.web.ts`.

## 4. Khởi động lỗi `cache store ... isn't defined`

Trong cấu hình cache, kho trong bộ nhớ tên là `memory` (không phải `array`).

## 5. Route ngoài `api` thiếu tên

Khi gặp lỗi `Routes outside the api context must be named with .name(..)`: thêm `.name("tên_route")` cho tất cả route trong `web`, `admin`, `app`, `mobile`.

## 6. `href(...)` báo lỗi khi biên dịch hoặc chạy

| Thông báo | Nguyên nhân & Cách sửa |
|---|---|
| `route not defined` | Sai tên route, hoặc module chưa đăng ký ở context hiện tại |
| `is ambiguous` | Có nhiều context cùng tên route; viết đủ tiền tố, ví dụ `web.notes.index` |
| `Missing required parameter` | Truyền thiếu tham số động, ví dụ `href('notes.show', { id: note.id })` |

## 7. Build bản dist bị từ chối vì đường dẫn viết cứng

`sao-dist` chặn mọi `href="/x"`, `navigate('/x')`, `'/api/...'`. Thay bằng `href('<tên route>', params)` hoặc `App.Router.href(...)` / `App.Router.go(...)`. Xem [Quy tắc URL & Route](url-and-routes).

## 8. App Desktop / Mobile không gọi được API

1. Kiểm tra `SAOLA_DIST_API_URL` đã là URL tuyệt đối (`https://api.example.com`) chưa.
2. Kiểm tra CORS trên server API đã mở cho origin của shell:
   - Tauri (macOS/Linux): `tauri://localhost`
   - Tauri (Windows): `http://tauri.localhost`
   - Electron: `app://saola`

## 9. `saola:agents` báo `differs`

Một tệp hướng dẫn trong `.agents/` hoặc `CLAUDE.md` đã được sửa cục bộ hoặc thuộc phiên bản cũ. Đổi tên hoặc backup tệp đó, chạy lại `cargo run -- saola:agents`, rồi đối chiếu hai bản.
