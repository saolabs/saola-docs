---
title: Tham chiếu CLI
description: Toàn bộ lệnh Cargo của saola-kit, preset cấu hình, tham số và biến môi trường.
---

# Tham chiếu CLI

Mọi lệnh `saola:*` đều chạy từ thư mục gốc dự án Rust (nơi chứa `Cargo.toml` và `sao.config.json`) qua `cargo run -- <lệnh> [tham_số]`.

## Nhóm lệnh cấu hình

### `saola:install`

Khởi tạo `src/saola.rs`, các context ban đầu (`web`, `app`, `mobile`, `api`), view `.sao` mẫu, `resources/views/_system/app.html` và gỡ route `/` mặc định của skeleton. Các tệp có sẵn không bao giờ bị ghi đè.

```bash
cargo run -- saola:install
```

### `saola:config:init`

Sinh hoặc đặt lại cấu hình `apps` và `defaults` trong `sao.config.json` theo preset chuẩn:

```bash
cargo run -- saola:config:init \
  --preset <default|native|unified|split-mobile|per-platform|multi-app> \
  [--name "Tên App"] [--id com.acme.app] [--api-url URL] [--force]
```

| Preset | Context được tạo | Ánh xạ đích |
|---|---|---|
| `native` | `web`, `app` | Web (SSR), macOS/iOS (SwiftUI), Android (Compose), desktop (native Rust) |
| `unified` | `web` | Web (SSR), Desktop (Tauri), Mobile (Tauri) dùng chung `web` |
| `default` | `web`, `app` | Web (SSR), Desktop (`app` Tauri), Mobile (`app` Tauri) |
| `split-mobile` | `web`, `app`, `mobile` | Tách context `mobile` kế thừa `app` |
| `per-platform` | `web`, `desktop`, `ios`, `android` | Mỗi nền tảng một context riêng |
| `multi-app` | `web`, `app`, `admin`, `admin_mobile` | Tách riêng app người dùng và app quản trị |

### `saola:context:add` & `saola:app:target`

```bash
# Thêm context mới kèm cây thư mục chuẩn
cargo run -- saola:context:add admin --mode standalone --mkdir

# Gán đích phát hành cho một app
cargo run -- saola:app:target main ios --context web --engine swiftui
cargo run -- saola:app:target main android --context web --engine compose

# Xem bảng cấu hình đã phân giải
cargo run -- saola:config:show
```

## Nhóm lệnh nền tảng & build

| Lệnh | Mục đích |
|---|---|
| `saola:add [targets...]` | Cài gói npm và vỏ nền tảng (`web`, `native`, `electron`, `ios`, `android`) |
| `saola:platform:init` | Tạo các tệp thiếu như `Info.plist`, `SaolaNativeApp.swift`, cấu hình Gradle Android và Electron |
| `saola:export-dist` | Xuất bảng route và URL liên context ra `storage/saola/dist-runtime.json` |
| `saola:build [spec]` | Build `all`, `web`, `desktop`, `ios`, `android`, `macos`, `windows`, `linux` hoặc `<app>:<target>` |

## Các cờ hay dùng của `saola:build`

| Cờ | Tác dụng |
|---|---|
| `--codegen-only` | Xuất runtime và sinh mã `.swift`/`.kt`/JS mà không chạy Xcode/Gradle/Tauri |
| `--no-installer` | Biên dịch `.app` / binary nhưng bỏ qua bước đóng `.dmg` hay `.ipa` |
| `--device` | Biên dịch iOS cho thiết bị thật (`iphoneos` `arm64`) thay vì Simulator |
| `--release` | Bật tối ưu chế độ phát hành |
| `--skip-export` | Tái sử dụng `storage/saola/dist-runtime.json` hiện có |

### Bước tiếp theo

Xem hướng dẫn build gói web lên production trong [Web](web).
