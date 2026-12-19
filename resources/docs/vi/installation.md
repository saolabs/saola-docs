---
title: Cài đặt
description: Công cụ cần có, khởi tạo dự án Laravel for Rust, thêm Saola Kit và chạy bản build đầu tiên.
---

# Cài đặt

Hướng dẫn này trình bày cách tạo ứng dụng Saola mới trên Laravel for Rust và biên dịch cho web cùng các nền tảng đóng gói.

## Yêu cầu môi trường

Cài đặt sẵn trên máy phát triển:

- **Rust & Cargo**: `rustup` với Rust 1.99+ (edition 2024).
- **Node.js**: Node.js 22.12+ (cho Vite và `@saolabs/builder`).
- **Laravel CLI**: `cargo install laravel-cli`
- **Saola Compiler**: `cargo install saola-compiler` (cung cấp lệnh `rust-saoc`).
- **Desktop (Tauri)**: Xcode Command Line Tools trên macOS; WebKitGTK + `build-essential` trên Linux; WebView2 + MSVC Build Tools trên Windows.
- **Apple Native (iOS & macOS)**: macOS đã cài Xcode.
- **Android Native (Compose)**: JDK 21 và Android SDK (cấu hình `ANDROID_HOME`).

## Bước 1: Tạo ứng dụng và thêm `saola-kit`

```bash
laravel new my-app --rust
cd my-app
```

```bash
cargo add saola-kit --features page,tokens
```

Đăng ký `SaolaServiceProvider` trong `src/app.rs` ngay sau `Application::configure()`:

```rust
.with_providers(|providers| {
    providers.add(saola_kit::SaolaServiceProvider::new());
})
```

Chạy lệnh cài đặt để tạo `src/saola.rs`, các context mặc định, view `.sao` mẫu và `resources/views/_system/app.html`:

```bash
cargo run -- saola:install
```

Dùng Claude Code, Codex hay Cursor thì chạy `cargo run -- saola:agents` ngay sau bước này: xem [Làm việc với AI coding agent](ai-agents).

Nếu dự án dùng session hoặc bảng trong database, cấu hình `DATABASE_URL` trong `.env` rồi chạy:

```bash
cargo run -- migrate
```

## Bước 2: Khởi tạo `sao.config.json`

Dùng `saola:config:init` để sinh cấu hình đa nền tảng thay vì viết tay:

```bash
cargo run -- saola:config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

Kiểm tra bảng đích đã phân giải bất cứ lúc nào:

```bash
cargo run -- saola:config:show
```

## Bước 3: Cài phụ thuộc frontend & khởi tạo thư mục nền tảng

```bash
cargo run -- saola:add web native
cargo run -- saola:platform:init
```

## Bước 4: Build và chạy cục bộ

```bash
cargo run -- saola:build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

Mở `http://127.0.0.1:8000` trên trình duyệt để xem ứng dụng `.sao` render SSR và hydrate hoạt động.
