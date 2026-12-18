---
title: Cấu trúc dự án
description: Vị trí các module Rust, view .sao, stylesheet, bản dịch và mã sinh ra cho từng nền tảng.
---

# Cấu trúc dự án

Một dự án Saola kết hợp backend Laravel for Rust tiêu chuẩn với các thư mục context ngăn nắp cho giao diện, tài nguyên, ngôn ngữ và dự án nền tảng đích.

## Cây thư mục chuẩn

```text
my-app/
├── Cargo.toml
├── package.json
├── sao.config.json
├── lang/
│   ├── en/
│   │   └── web.json
│   └── vi/
│       └── web.json
├── resources/
│   ├── views/
│   │   └── _system/
│   │       └── app.html
│   └── saola/
│       └── web/
│           ├── app/
│           ├── assets/
│           │   └── css/
│           │       └── app.css
│           └── views/
│               ├── components/
│               ├── layouts/
│               │   └── site.sao
│               └── modules/
│                   └── home/
│                       └── index.sao
├── platforms/
│   ├── web/
│   │   └── generated/        # Mã sinh ra (không sửa trực tiếp)
│   ├── tauri/
│   ├── ios/
│   └── android/
├── storage/
│   └── saola/
│       ├── dist-runtime.json
│       └── ui-libraries.json
└── src/
    ├── app.rs
    ├── saola.rs
    ├── modules/
    └── routes/
```

## Ý nghĩa các thư mục chính

| Đường dẫn | Vai trò |
|---|---|
| `src/saola.rs` | Cấu hình `SaolaServiceProvider`, các context (`web`, `api`, `app`) và danh sách module |
| `src/modules/` | Các module Rust cài đặt `SaolaModule` (route và handler trả về page) |
| `resources/saola/<context>/views/` | Toàn bộ layout, component và trang `.sao` của từng context |
| `resources/saola/<context>/assets/css/` | Stylesheet được `@saolabs/builder` và `rust-saoc native-build` tự động nạp |
| `lang/<locale>/<context>.json` | Kho từ điển bản dịch cấp riêng cho từng context (`trans('web.nav.home')`) |
| `resources/views/_system/app.html` | Khung HTML gốc bao quanh tài liệu SSR |
| `platforms/<target>/generated/` | Mã compiler sinh ra — tuyệt đối không sửa tay vì sẽ bị ghi đè mỗi lần build |

## Quy ước gọi tên view

Tên view dùng dấu chấm tính từ thư mục `views/` của context:

- `resources/saola/web/views/layouts/site.sao` → `layouts.site` (`__layout__ + 'site'`)
- `resources/saola/web/views/components/docs-nav.sao` → `components.docs-nav` (`__component__ + 'docs-nav'`)
- `resources/saola/web/views/modules/docs/show.sao` → `web.modules.docs.show`

### Bước tiếp theo

Tìm hiểu cấu trúc chi tiết của một tệp giao diện trong [Tệp .sao](sao-file).
