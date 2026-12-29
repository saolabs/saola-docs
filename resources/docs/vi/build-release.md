---
title: Build & Phát hành
description: Xuất metadata runtime, cấu hình biến môi trường và phát hành đồng bộ web, desktop lẫn mobile.
---

# Build & Phát hành

`saola-kit` và `@saolabs/builder` điều phối toàn bộ quy trình xuất bảng route, biên dịch view, đóng gói Vite và build nhị phân từ một tệp `sao.config.json`.

## Xuất metadata runtime (`saola export-dist`)

Các bản đóng gói (Tauri, Electron, iOS, macOS, Android) không thể chạy trực tiếp router Rust nên cần `saola export-dist` xuất bảng route và cấu hình ứng dụng ra `storage/saola/dist-runtime.json`:

```bash
saola export-dist
```

`saola build` tự động chạy bước này trừ khi có cờ `--skip-export`.

## Biến môi trường khi đóng gói

| Biến | Tác dụng |
|---|---|
| `SAOLA_DIST_API_URL` | Địa chỉ backend server gắn cứng vào bản đóng gói (vd `https://api.example.com`). Khi phát hành, đặt trong `.env.production` |
| `SAOLA_COMPILER` | Đường dẫn tới binary `rust-saoc` tùy chọn |
| `SAOLA_NATIVE_DIR` | Đường dẫn tới bản clone `saola-native` cục bộ khi build iOS/macOS/Android |
| `SAOLA_IOS_PROVISION_PROFILE` | **Tên** provisioning profile (không phải đường dẫn tệp) dùng để ký bản `--device --release` |

## Lệnh build phát hành

Điền địa chỉ server vào `.env.production` (do `saola config:init` và `saola platform:init` tạo sẵn). Bản build có `--release` đọc tệp này cho mọi đích; build không có `--release` vẫn dùng địa chỉ local. Giá trị đặt trong shell hoặc CI được ưu tiên. Tệp này chỉ chứa cấu hình công khai: không để khóa bí mật ở đây, và commit tệp nếu CI build bản phát hành. Bản release còn trỏ `localhost` sẽ bị dừng.

```dotenv
# .env.production
SAOLA_DIST_API_URL=https://api.example.com
```

```bash
# 1. Kiểm tra danh sách target và URL đã phân giải
saola config:show --release

# 2. Build toàn bộ target đã bật
saola build all --release

# 3. Hoặc build từng target riêng lẻ
saola build web --release
saola build main:desktop --release
saola build main:ios --device --release
saola build main:android --release
```

## Danh sách kiểm tra trước khi phát hành

1. Chạy `saola check`: cú pháp, API chỉ có trên web và kiểu của mọi tệp `.sao`, `.ts`.
2. Chạy `npm run build:sao -- --check`: view đã biên dịch và commit khớp với nguồn.
3. Đảm bảo không còn đường dẫn nội bộ viết cứng trong `.sao` (các bản build app sẽ từ chối nếu thiếu chú thích cho phép).
4. Xác nhận `cargo test` chạy xanh toàn bộ module Rust và bài kiểm thử SSR của ứng dụng.
5. Với app native, chạy `saola build main:ios --codegen-only` và `saola build main:android --codegen-only` rồi đọc cảnh báo: không view nào được báo `UNSUPPORTED`.
6. Kiểm thử giao diện web ở cả màn rộng (`>= 900px`) và màn hẹp (`390px`), đối chiếu với app iOS/Android thật.
