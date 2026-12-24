---
title: Web (SSR + SPA + SEO)
description: Quy trình build gói SSR MiniJinja và SPA Vite, cấu hình cache-busting, tối ưu SEO (meta, hreflang, sitemap, robots.txt) và xuất static SPA.
---

# Web (SSR + SPA + SEO)

Đích `web` biên dịch các view `.sao` cho SSR phía Rust đồng thời đóng gói JavaScript và CSS qua Vite để trình duyệt nhận HTML tức thì kèm tương tác SPA mượt mà — mà **không bắt buộc** phải cài `saola-ui` hay SDK di động.

## 1. Build gói Web

```bash
# Build dev (nhanh, chưa minify)
cargo run -- saola:build web

# Build production (minify JS/CSS qua Vite)
cargo run -- saola:build web --release
```

Khi chạy `saola:build web`:
1. `saola-kit` xuất bảng route runtime ra `storage/saola/dist-runtime.json`.
2. `rust-saoc` biên dịch toàn bộ `.sao` trong context `web` sang:
   - Template **MiniJinja**: `resources/views/web/` (và `resources/views/saolaui/` nếu có dùng `saola-ui`).
   - Module **JS/TS**: `platforms/web/generated/js/`.
3. Vite đóng gói tài nguyên tối ưu vào `public/saola/web/web.js` và `public/saola/web/web.css`.

## 2. Chạy server & Cache-busting

```bash
# Phát triển cục bộ
cargo run -- serve --host 127.0.0.1 --port 8030

# Production
cargo build --release
./target/release/my-app serve --host 0.0.0.0 --port 8030
```

> [!TIP]
> Trong `resources/views/_system/app.html`, luôn gắn tham số phiên bản `?v=...` cho `/saola/{{ saola_context }}/{{ saola_context }}.css?v=...` và `.js?v=...` mỗi lần phát hành để trình duyệt không dùng nhầm cache cũ sau khi cập nhật giao diện.

## 3. Xuất Static SPA (`sao-dist`)

Nếu bạn muốn host giao diện Web dưới dạng static SPA (Nginx, Cloudflare Pages, CDN) gọi về API Rust riêng:

```bash
cargo run -q -- saola:export-dist
SAOLA_DIST_API_URL=https://api.example.com npx sao-dist --app main:web --mode spa
```

`sao-dist` tự động chuyển router sang chế độ phù hợp, gắn `apiUrl` tuyệt đối và chuyển xác thực sang Bearer token.

## 4. Cấu hình chuẩn SEO (`meta`, `hreflang`, `sitemap.xml`, `robots.txt`)

Vì `ContextTarget::WebHydrate` trả về HTML thật cho mọi GET request:

- **Thẻ meta từng trang**: Khai báo ở đầu `<template>` trong `.sao`:
  ```sao
  @section('meta:title', page.title + ' — ' + trans('web.name'))
  @section('meta:description', page.description)
  @section('meta:canonical', seo.canonical)
  ```
- **Đa ngôn ngữ (`hreflang`)**: `resources/views/_system/app.html` tự lặp qua `seo.alternates` để in `<link rel="alternate" hreflang="...">` và `x-default`.
- **Liên kết thu thập được**: Mọi điều hướng chính dùng `<a href="{{ href(...) }}">` hoặc `saolaui::NavItem :to` để render thẻ `<a>` chuẩn cho bot tìm kiếm.
- **`robots.txt` và `sitemap.xml`**: Đăng ký route `/robots.txt` (có `Allow: /`, chặn `/admin`, `/api/` và trỏ `Sitemap: <APP_URL>/sitemap.xml`) cùng `/sitemap.xml` trả `application/xml`.
