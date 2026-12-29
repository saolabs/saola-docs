---
title: Web (SSR + SPA + SEO)
description: Phát triển và build SSR MiniJinja cùng SPA Vite, tối ưu SEO (meta, hreflang, sitemap, robots.txt) và xuất static SPA.
---

# Web (SSR + SPA + SEO)

Đích `web` biên dịch các view `.sao` cho SSR phía Rust đồng thời đóng gói JavaScript và CSS qua Vite để trình duyệt nhận HTML tức thì kèm tương tác SPA mượt mà — mà **không bắt buộc** phải cài `saola-ui` hay SDK di động.

## 1. Phát triển

```bash
npm run dev
```

Lệnh này chạy cùng lúc server, hàng đợi, bộ biên dịch `.sao` và Vite. Lưu một tệp `.sao` là view được biên dịch, trang tải lại với HTML và script mới từ server. View nào biên dịch lỗi thì các dòng `sao` trong đầu ra cho biết vị trí. Kiểu được kiểm riêng bằng `saola check`.

## 2. Build và chạy server

```bash
saola build web
cargo build --release
./target/release/my-app serve --host 0.0.0.0 --port 8030
```

`saola build web` làm hai việc:

1. `saola compile` biến view của context `web` thành template **MiniJinja** trong `resources/views/web/` và module **TypeScript** trong `resources/js/saola/web/`. Commit cả hai; server chạy không cần Node.
2. `npm run build` để Vite đóng gói `resources/js/web.ts` và `resources/saola/web/assets/css/app.css` vào `public/build/`.

Khung `resources/views/_system/app.html` nạp gói đó bằng `vite([...])`. Tên tệp có mã băm nên trình duyệt không bao giờ ghép script cũ với HTML mới.

> [!NOTE]
> Dự án tạo bằng `saola-kit` cũ hơn 0.9 nạp `/saola/web/web.js` và `/saola/web/web.css` trong khung HTML. Cách đó vẫn build được, đầu ra ở `public/saola/web/`. Với dự án đó, thêm `?v=...` vào hai địa chỉ mỗi lần phát hành, và chạy `saola build web` sau mỗi lần sửa vì `npm run dev` không cập nhật hai tệp này.

## 3. Xuất Static SPA (`saola dist`)

Nếu bạn muốn host giao diện Web dưới dạng static SPA (Nginx, Cloudflare Pages, CDN) gọi về API Rust riêng:

```bash
saola export-dist
SAOLA_DIST_API_URL=https://api.example.com saola dist web
```

Tệp nằm trong `build/web`. Muốn một context luôn là bản tĩnh, đặt chế độ `spa` cho đích đó trong `sao.config.json` (`{ "context": "admin", "mode": "spa" }`) rồi dùng `saola build`.

`saola dist` tự động chuyển router sang chế độ phù hợp, gắn `apiUrl` tuyệt đối và chuyển xác thực sang Bearer token. Trên server, cho phép origin của site trong `src/config/cors.rs`; nếu site còn ghi vào route của context `web` thì khai thêm trong `SameOrigin::new().trust([...])`.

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
