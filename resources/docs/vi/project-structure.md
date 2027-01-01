---
title: Cấu trúc dự án
description: Vị trí các module Rust, view .sao, stylesheet, bản dịch và mã sinh ra cho từng nền tảng.
---

# Cấu trúc dự án

Một dự án Saola kết hợp backend Laravel for Rust tiêu chuẩn với các thư mục context ngăn nắp cho giao diện, tài nguyên, ngôn ngữ và dự án nền tảng đích. `saola install` tạo những tệp đầu tiên; các thư mục còn lại thêm khi cần.

## Cây thư mục chuẩn

```text
my-app/
├── Cargo.toml
├── package.json
├── sao.config.json
├── .env.production           # Địa chỉ server của bản phát hành
├── vite.config.ts
├── vite.saola.ts
├── lang/
│   ├── en/
│   │   └── web.json
│   └── vi/
│       └── web.json
├── resources/
│   ├── js/
│   │   ├── web.ts            # Điểm vào phía trình duyệt, Vite đóng gói
│   │   └── saola/            # Module view đã biên dịch (không sửa)
│   ├── views/
│   │   ├── _system/
│   │   │   └── app.html
│   │   └── web/              # Template đã biên dịch (không sửa)
│   └── saola/
│       ├── _common/          # Mã mọi context dùng chung
│       ├── web/
│       │   ├── app/
│       │   ├── assets/
│       │   │   └── css/
│       │   │       └── app.css
│       │   └── views/
│       │       ├── components/
│       │       ├── layouts/
│       │       │   └── site.sao
│       │       └── modules/
│       │           └── home/
│       │               └── index.sao
│       ├── app/              # Cùng cách chia thư mục như web/
│       └── mobile/
├── platforms/
│   ├── web/
│   │   └── generated/        # Mã sinh ra (không sửa trực tiếp)
│   ├── tauri/
│   ├── apple/                # Project Xcode cho iOS và macOS
│   └── android/
├── public/
│   └── build/
├── storage/
│   └── saola/
│       ├── dist-runtime.json
│       └── ui-libraries.json
├── tsconfig.json             # Cần để dịch script sang iOS, macOS và Android
└── src/
    ├── app.rs
    ├── saola.rs
    ├── modules/
    └── routes/
```

## Ý nghĩa các thư mục chính

| Đường dẫn | Vai trò |
|---|---|
| `src/saola.rs` | Cấu hình `SaolaServiceProvider`, các context (`web`, `app`, `mobile`, `api`) và danh sách module |
| `src/modules/` | Các module Rust cài đặt `SaolaModule` (route và handler trả về page) |
| `resources/saola/<context>/app/` | Service, helper phía client (xử lý dữ liệu, tương tác) dùng riêng cho context (cả web và các nền tảng khác); code dùng chung mọi context đặt ở `resources/saola/_common/`, nhập bằng `@common/…` |
| `resources/saola/<context>/views/` | Toàn bộ layout, component và trang `.sao` của từng context |
| `resources/saola/<context>/assets/css/` | Stylesheet được `@saolabs/builder` và `rust-saoc native-build` tự động nạp |
| `lang/<locale>/<context>.json` | Kho từ điển bản dịch cấp riêng cho từng context (`trans('web.nav.home')`) |
| `resources/views/_system/app.html` | Khung HTML gốc bao quanh tài liệu SSR |
| `resources/js/web.ts`, `vite.saola.ts` | Điểm vào phía trình duyệt của context `web` và các tên import cho Vite (`@web/…`) |
| `resources/views/<context>/`, `resources/js/saola/<context>/` | Đầu ra của `saola compile`: commit, không sửa tay |
| `public/build/` | Script và stylesheet của website, do `saola build web` ghi |
| `.env.production` | `SAOLA_DIST_API_URL` cho `saola build --release`; chỉ chứa cấu hình công khai |
| `platforms/<name>/generated/` | Mã sinh ra khi build app — tuyệt đối không sửa tay vì sẽ bị ghi đè mỗi lần build |

## Quy ước gọi tên view

Tên view gồm tên context rồi tới đường dẫn bên trong thư mục `views/`, nối bằng dấu chấm:

- `resources/saola/web/views/layouts/site.sao` → `web.layouts.site` (`__layout__ + 'site'`)
- `resources/saola/web/views/components/docs-nav.sao` → `web.components.docs-nav` (`__component__ + 'docs-nav'`)
- `resources/saola/web/views/modules/docs/show.sao` → `web.modules.docs.show`
