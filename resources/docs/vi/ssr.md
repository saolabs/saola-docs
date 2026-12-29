---
title: SSR & Hydration
description: Cách _system/app.html, MiniJinja SSR, dữ liệu khởi tạo APP_CONFIGS và hydrate trình duyệt phối hợp với nhau.
---

# SSR & Hydration

Trên web, Saola render toàn bộ HTML ngay trên server Rust để hiển thị tức thì và tối ưu SEO, sau đó hydrate DOM sẵn có trên trình duyệt mà không phải dựng lại cây phần tử.

## Khung HTML hệ thống (`_system/app.html`)

Mỗi trang SSR đều lồng layout của mình vào `resources/views/_system/app.html`:

```html
<!doctype html>
<html lang="{{ locale }}">
<head>
  <meta charset="utf-8">
  <title>{{ page_title | trim }}</title>
  {{ vite(["resources/saola/web/assets/css/app.css", "resources/js/web.ts"]) }}
</head>
<body>
  <div id="app-root" data-server-rendered="{{ 'true' if page_body else 'false' }}">{{ page_body }}</div>
  <script>window.APP_CONFIGS = {{ saola_boot_json | safe }};</script>
  {% if saola_ssr_boot_json %}<script type="application/json" data-ref="saola-ssr">{{ saola_ssr_boot_json | safe }}</script>{% endif %}
</body>
</html>
```

`vite([...])` in ra thẻ script và stylesheet: lấy từ server Vite khi chạy `npm run dev`, từ `public/build` ở production. `saola install` ghi tệp này và bạn được tự do sửa. Dự án tạo bằng `saola-kit` cũ hơn 0.9 dùng liên kết `/saola/<context>/<context>.css` và `.js` ở chỗ đó.

## Truyền thẻ meta từ trang `.sao`

Trang khai báo thẻ `<head>` bằng `@section(...)`:

```sao
@section('meta:title', page.title + ' — ' + trans('web.name'))
@section('meta:description', page.description)
@section('meta:canonical', seo.canonical)
```

Các section này điền trực tiếp vào `{% block section__meta_title %}`, `{% block section__meta_description %}` và `{% block section__meta_canonical %}` trong `_system/app.html`.

## Quy trình hydrate

1. `rust-saoc` biên dịch mỗi view `.sao` thành cả template MiniJinja (cho Rust) và module JS/TS (cho Vite).
2. `saola-kit` tuần tự hóa `@props` và ngữ cảnh runtime (`routes`, `i18n`, `site`, `auth`) vào `saola-ssr` và `APP_CONFIGS`.
3. Khi `@saolabs/client` nạp trên trình duyệt, runtime gắn listener sự kiện, khôi phục `@state` / `@computed` từ dữ liệu SSR và kích hoạt router SPA.

## `@await` và `SaolaPageData`

Đặt `@await` sau các khai báo của trang nhận dữ liệu từ handler Rust. Khi điều hướng SPA trên web, `@saolabs/client` đợi JSON envelope trước khi gắn view mới. Trên SwiftUI và Jetpack Compose, `SaolaPageData` vẽ ngay bằng giá trị mặc định của `@props` rồi tự cập nhật ngay khi `GET <apiUrl><route.path>` trả về.
