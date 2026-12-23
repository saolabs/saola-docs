---
title: Build & Phát hành
description: Xuất metadata runtime, cấu hình biến môi trường và phát hành đồng bộ web, desktop lẫn mobile.
---

# Build & Phát hành

`saola-kit` và `@saolabs/builder` điều phối toàn bộ quy trình xuất bảng route, biên dịch view, đóng gói Vite và build nhị phân từ một tệp `sao.config.json`.

## Xuất metadata runtime (`saola:export-dist`)

Các bản đóng gói (Tauri, Electron, iOS, macOS, Android) không thể chạy trực tiếp router Rust nên cần `saola:export-dist` xuất bảng route và cấu hình ứng dụng ra `storage/saola/dist-runtime.json`:

```bash
cargo run -- saola:export-dist
```

`saola:build` tự động chạy bước này trừ khi có cờ `--skip-export`.

## Biến môi trường khi đóng gói

| Biến | Tác dụng |
|---|---|
| `SAOLA_DIST_API_URL` | Địa chỉ backend server gắn cứng vào bản đóng gói (vd `https://api.example.com`) |
| `SAOLA_COMPILER` | Đường dẫn tới binary `rust-saoc` tùy chọn |
| `SAOLA_NATIVE_DIR` | Đường dẫn tới bản clone `saola-native` cục bộ khi build iOS/macOS/Android |
| `SAOLA_IOS_PROVISION_PROFILE` | Provisioning profile dùng khi xuất `.ipa` với `--device` |

## Lệnh build phát hành

```bash
# 1. Kiểm tra danh sách target và URL đã phân giải
SAOLA_DIST_API_URL=https://docs.saolabs.dev cargo run -- saola:config:show

# 2. Build toàn bộ target đã bật
SAOLA_DIST_API_URL=https://docs.saolabs.dev cargo run -- saola:build all --release

# 3. Hoặc build từng target riêng lẻ
cargo run -- saola:build web --release
cargo run -- saola:build main:desktop --release
cargo run -- saola:build main:ios --device --release
cargo run -- saola:build main:android --release
```

## Danh sách kiểm tra trước khi phát hành

1. Đảm bảo không còn đường dẫn nội bộ viết cứng trong `.sao` (`sao-dist` sẽ từ chối build nếu thiếu chú thích cho phép).
2. Xác nhận `cargo test` chạy xanh toàn bộ module Rust và bài kiểm thử SSR của ứng dụng.
3. Kiểm tra `rust-saoc native-build` báo `0 view chưa hỗ trợ` cho cả `--emit=swiftui` và `--emit=compose`.
4. Kiểm thử giao diện web ở cả màn rộng (`>= 900px`) và màn hẹp (`390px`), đối chiếu với app iOS/Android thật.
