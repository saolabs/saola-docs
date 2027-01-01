---
title: Xử lý sự cố
description: Tổng hợp các lỗi thường gặp khi cài đặt, biên dịch .sao, hydrate, cache CSS/JS, CORS và đóng gói app Saola cùng cách khắc phục nhanh.
---

# Xử lý sự cố

## 1. Cargo kéo hai bản `laravel-rust` hoặc lệch phiên bản `saola-ui`

Nếu dự án kéo hai phiên bản `laravel-rust` hoặc lệch phiên bản `saola-ui` cục bộ, kiểm tra bằng:

```bash
cargo tree -d
```

Dùng các phiên bản đi cùng nhau trong `Cargo.toml`: `laravel-rust = "0.7"`, `saola-kit = "0.9"`, `saola-ui = "0.4"`, và `0.5` cho `saola-admin`, `saola-permission`.

## 2. Giao diện vỡ layout hoặc bấm không phản hồi sau khi deploy

- **Chỉ deploy một phần bản build**: `saola build web` ghi `public/build` và `resources/views/<context>` cùng lúc. Phải deploy cả hai từ cùng một lần build, nếu không script sẽ lệch với HTML của server.
- **Thiếu cache-busting (dự án tạo trước `saola-kit` 0.9)**: khung HTML của các dự án này nạp `web.css` và `web.js` với tên cố định, nên cần gắn `?v=...` cho cả hai trong `resources/views/_system/app.html`. Từ 0.9 tên tệp đã kèm mã băm nên không cần nữa.
- **View chưa bọc `_system/app.html`**: Kiểm tra mã nguồn HTML trang; nếu thiếu `<script type="module">`, thường do `rust-saoc` trên `PATH` quá cũ. Cập nhật rồi build lại:
  ```bash
  cargo install saola-compiler --force
  saola build web
  ```

## 3. `saola check` báo dùng `window`, `document`, `fetch`

Mã dùng chung trong `.sao` không được đụng DOM hay biến toàn cục trình duyệt vì còn biên dịch sang SwiftUI/Compose. Hãy:
- Dùng `@state` / `@bind` thay cho thao tác DOM trực tiếp.
- Dùng `App.Http` thay `fetch`, `App.Router` thay `window.location`, và `App.Storage` thay `localStorage` trên iOS và Android ([trên web](state)).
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

`saola dist` chặn mọi `href="/x"`, `navigate('/x')`, `'/api/...'`. Thay bằng `href('<tên route>', params)`, hoặc `go('<tên route>', params)` khi mở trang từ script. Xem [Quy tắc URL & Route](url-and-routes).

## 8. App Desktop / Mobile không gọi được API

1. Kiểm tra `SAOLA_DIST_API_URL` đã là URL tuyệt đối (`https://api.example.com`) chưa.
2. Kiểm tra CORS trên server API đã mở cho origin của shell:
   - Tauri (macOS/Linux): `tauri://localhost`
   - Tauri (Windows): `http://tauri.localhost`
   - Electron: `app://saola`

## 9. `saola agents` báo `differs`

Một tệp hướng dẫn trong `.agents/` hoặc `CLAUDE.md` đã được sửa cục bộ hoặc thuộc phiên bản cũ. Đổi tên hoặc backup tệp đó, chạy lại `saola agents`, rồi đối chiếu hai bản.

## 10. Báo `UNSUPPORTED` khi build cho Windows hoặc Linux

Trên hai hệ này, engine `native` chưa vẽ được phần lớn màn hình thật. Chuyển sang Tauri bằng `saola app:target main windows --engine tauri` (và `linux`): xem [Desktop](desktop).
