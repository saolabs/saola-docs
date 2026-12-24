---
title: Cài đặt
description: Hướng dẫn cài đặt Saola theo từng nhu cầu: chỉ làm Web (SSR/SPA/SEO), đóng gói Tauri/Electron hoặc biên dịch Native thuần (SwiftUI & Compose).
---

# Cài đặt

Không phải dự án nào cũng cần cài toàn bộ công cụ di động hay thư viện `saola-ui`. Tùy vào mục tiêu phát hành, bạn chỉ cần cài đúng phần mình dùng với số bước tương ứng:

| Nhu cầu | Công cụ hệ thống cần thêm | `saola-ui` | Lệnh cài chính |
|---|---|---|---|
| **1. Chỉ làm Web** (SSR + SPA + SEO) | Rust + Node.js | **Không bắt buộc** (dùng HTML/CSS, Tailwind…) | `saola:add web` |
| **2. Web + Tauri / Electron** (Desktop & Mobile WebView) | Rust + Node.js + Tauri OS deps *(hoặc chỉ Node cho Electron)* | **Không bắt buộc** (tái sử dụng nguyên UI web) | `saola:add web native` *(hoặc `electron`)* |
| **3. Web + Native thuần** (SwiftUI & Jetpack Compose) | Rust + Node.js + Xcode (Apple) + JDK 21 & Android SDK/NDK | **Nên/Cần cài** (`saola-ui` ánh xạ sang SwiftUI/Compose) | `cargo add saola-ui`, `--preset native`, `saola:add web native ios android`, `saola:platform:init` |

## Yêu cầu môi trường chung

- **Rust & Cargo**: `rustup` với Rust 1.99+ (edition 2024).
- **Node.js**: Node.js 22.12+ (cho Vite, `@saolabs/client` và `@saolabs/builder`).
- **Laravel CLI**: `cargo install laravel-cli`
- **Saola Compiler**: `cargo install saola-compiler` (cung cấp lệnh `rust-saoc`).
- **VS Code Extension (khuyến nghị)**: Cài [Saola for VS Code](https://marketplace.visualstudio.com/items?itemName=saolabs.saola-language-support) (`code --install-extension saolabs.saola-language-support`).

*(Chỉ cài thêm nếu dùng Desktop/Mobile)*:
- **Desktop Tauri**: Xcode Command Line Tools (macOS); WebKitGTK + `build-essential` (Linux); WebView2 + MSVC Build Tools (Windows).
- **Apple Native (iOS & macOS)**: macOS đã cài Xcode.
- **Android Native (Compose hoặc Tauri Android)**: JDK 17/21, Android SDK và NDK (`JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`).

---

## Bước nền tảng (dùng chung cho mọi nhu cầu)

### 1. Tạo dự án Laravel for Rust và thêm `saola-kit`

```bash
laravel new my-app --rust
cd my-app
cargo add saola-kit --features page,tokens
```

Đăng ký `SaolaServiceProvider` trong `src/app.rs` ngay sau `Application::configure()`:

```rust
.with_providers(|providers| {
    providers.add(saola_kit::SaolaServiceProvider::new());
})
```

### 2. Khởi tạo khung Saola

```bash
cargo run -- saola:install
```

Lệnh này tạo `src/saola.rs`, các context mặc định, view `.sao` mẫu và `resources/views/_system/app.html`.

- Nếu dùng Claude Code, Codex hay Cursor, chạy thêm `cargo run -- saola:agents`: xem [Làm việc với AI coding agent](ai-agents).
- Nếu dự án dùng session hoặc bảng trong database, cấu hình `DATABASE_URL` trong `.env` rồi chạy:
  ```bash
  cargo run -- migrate
  ```

Tiếp theo, chọn **1 trong 3 lộ trình** bên dưới theo nhu cầu của bạn.

---

## Lộ trình 1: Chỉ làm Web (SSR + SPA + SEO)

Phù hợp khi bạn chỉ cần website có **MiniJinja SSR**, **hydrate thành SPA**, **chuẩn SEO**, hoặc xuất static SPA. Bạn **không cần** cài `saola-ui`, không cần Tauri, Xcode hay Android SDK, và không cần chạy `saola:platform:init`.

### Bước 1: Cài gói frontend Web

```bash
cargo run -- saola:add web
```

Lệnh này chỉ cài `package.json` (`type: module`), `saola-compiler`, `@saolabs/client`, `@saolabs/builder` và `vite`. Bạn có thể viết `.sao` bằng HTML/CSS thuần hoặc Tailwind CSS tùy ý.

### Bước 2: Build và chạy server

```bash
cargo run -- saola:build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

Mở `http://127.0.0.1:8000` để xem ứng dụng `.sao` render SSR ngay request đầu và hydrate thành SPA.

---

## Lộ trình 2: Web + App Desktop / Mobile với Tauri (hoặc Electron)

Phù hợp khi bạn muốn đóng gói chính giao diện Web (HTML/CSS/Tailwind hoặc `saola-ui`) thành ứng dụng Desktop (`Windows / macOS / Linux`) hoặc Mobile bằng WebView shell qua `sao-dist`. Bạn **vẫn không bắt buộc** cài `saola-ui`.

### Bước 1: Khởi tạo `sao.config.json` (preset `default` hoặc `unified`)

```bash
cargo run -- saola:config:init \
  --preset default \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

*(Dùng `--preset unified` nếu muốn Web và Desktop/Mobile dùng chung một context `web`.)*

### Bước 2: Cài đặt Web + Shell đóng gói

- **Dùng Tauri (mặc định)**:
  ```bash
  cargo run -- saola:add web native
  # Nếu muốn đóng gói thêm iOS/Android qua Tauri:
  # cargo run -- saola:add web native ios android
  ```
  Lệnh sẽ cài `@tauri-apps/cli`, khởi tạo `platforms/tauri/src-tauri` và gắn `saola-tauri` để lưu Bearer token an toàn vào Keychain/Keystore của hệ điều hành.
- **Hoặc dùng Electron** (chỉ cần Node.js):
  ```bash
  cargo run -- saola:app:target main desktop --engine electron
  cargo run -- saola:add web electron
  ```

### Bước 3: Build Web và App

```bash
cargo run -- saola:build web
cargo run -- saola:build desktop
```

Xem thêm chi tiết chạy `tauri dev` và đóng gói phát hành tại [Desktop](desktop).

---

## Lộ trình 3: Web + Native thuần (SwiftUI, Jetpack Compose & Rust Desktop)

Phù hợp khi bạn muốn biên dịch `.sao` thẳng ra **SwiftUI** (iOS/macOS), **Jetpack Compose** (Android) và **Rust desktop** mà **không dùng WebView**.

### Bước 1: Thêm `saola-ui`

Thêm `saola-ui` để các component `@use saolaui::{ ... }` biên dịch đồng bộ sang Web CSS, SwiftUI, Jetpack Compose và Rust desktop:

```bash
cargo add saola-ui
```

### Bước 2: Khởi tạo `sao.config.json` với `--preset native`

```bash
cargo run -- saola:config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

Kiểm tra danh sách target đã phân giải:

```bash
cargo run -- saola:config:show
```

### Bước 3: Cài phụ thuộc và khởi tạo thư mục nền tảng

```bash
cargo run -- saola:add web native ios android
cargo run -- saola:platform:init
```

### Bước 4: Build và chạy

```bash
cargo run -- saola:build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

Và build từng nền tảng native:

```bash
cargo run -- saola:build main:ios
cargo run -- saola:build main:android
cargo run -- saola:build main:macos
```

---

## Tùy chọn: Thêm `saola-ui` cho dự án Web hoặc Tauri/Electron

Nếu bạn đi theo **Lộ trình 1** hoặc **Lộ trình 2** nhưng muốn dùng bộ 77 thành phần thích ứng có sẵn (`Theme`, `Scaffold`, `Menu`, `Modal`, `NavBar`...), chỉ cần chạy:

```bash
cargo add saola-ui
```

Sau đó dùng `@use saolaui::{ Theme, Scaffold, Button }` trong view `.sao`; `saola:build` sẽ tự động phát hiện và gom CSS của `saola-ui`.
