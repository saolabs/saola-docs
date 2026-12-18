---
title: Web
description: Build gói SSR và SPA bằng Vite, phục vụ tài nguyên tĩnh và cấu hình chuẩn SEO.
---

# Web

Đích `web` biên dịch các view `.sao` cho SSR phía Rust đồng thời đóng gói JavaScript và CSS qua Vite để trình duyệt nhận HTML tức thì kèm tương tác SPA mượt mà.

## Build gói web

```bash
cargo run -- saola:build web
```

Khi chạy `saola:build web`:

1. `rust-saoc` biên dịch toàn bộ `.sao` trong context web vào `platforms/web/generated/blade/` (MiniJinja) và `platforms/web/generated/js/` (module JS/TS).
2. `saola-ui` CSS được chép kèm và Vite đóng gói tài nguyên tối ưu vào `platforms/web/generated/public/saola/<context>/`.

## Chạy server

```bash
cargo run -- serve --host 127.0.0.1 --port 8000
```

Khi triển khai production, build bản release cho cả gói web lẫn binary Rust:

```bash
cargo run -- saola:build web --release
cargo build --release
```

## SEO, `robots.txt` và `sitemap.xml`

Vì context `WebHydrate` trả về HTML thật cho mọi GET request:

- Mỗi trang đặt `<title>`, `<meta name="description">` và `<link rel="canonical">` qua `@section('meta:...')`.
- Trang đa ngôn ngữ sinh thẻ `<link rel="alternate" hreflang="...">` trong `_system/app.html` và xuất `/sitemap.xml` kèm `xhtml:link`.
- Mọi liên kết chính (`<a href="{{ href(...) }}">` và `saolaui::NavItem :to`) render thành thẻ `<a>` chuẩn để máy tìm kiếm thu thập được.

### Bước tiếp theo

Đóng gói ứng dụng cho macOS, Windows và Linux trong [Desktop](desktop).
