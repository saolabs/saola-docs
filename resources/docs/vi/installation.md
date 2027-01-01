---
title: Cài đặt
description: Hướng dẫn cài đặt Saola theo từng nhu cầu: chỉ làm Web (SSR/SPA/SEO), đóng gói Tauri/Electron hoặc biên dịch Native thuần (SwiftUI & Compose).
---

# Cài đặt

Không phải dự án nào cũng cần cài toàn bộ công cụ di động hay thư viện `saola-ui`. Tùy vào mục tiêu phát hành, bạn chỉ cần cài đúng phần mình dùng với số bước tương ứng:

| Nhu cầu | Công cụ hệ thống cần thêm | `saola-ui` | Lệnh cài chính |
|---|---|---|---|
| **1. Chỉ làm Web** (SSR + SPA + SEO) | Rust + Node.js | **Không bắt buộc** (dùng HTML/CSS, Tailwind…) | `saola add web` |
| **2. Web + Tauri / Electron** (Desktop & Mobile WebView) | Rust + Node.js + Tauri OS deps *(hoặc chỉ Node cho Electron)* | **Không bắt buộc** (tái sử dụng nguyên UI web) | `saola add web native` *(hoặc `electron`)* |
| **3. Web + Native thuần** (SwiftUI & Jetpack Compose) | Rust + Node.js + Xcode (Apple) + JDK 21 & Android SDK/NDK | **Nên/Cần cài** (`saola-ui` ánh xạ sang SwiftUI/Compose) | `cargo add saola-ui`, `--preset native`, `saola add web native ios android`, `saola platform:init` |

## Cài đặt môi trường theo hệ điều hành

Trước khi tạo dự án, máy cần có **Rust 1.99+** (edition 2024), **Node.js 22.12+**, **Laravel CLI** (`laravel`) và **lệnh `saola`** kèm trình biên dịch `rust-saoc` (gói `saola-compiler`).

### macOS

```bash
# 1. Xcode Command Line Tools (cần cho trình biên dịch C/Rust và Tauri)
xcode-select --install

# 2. Rust & Cargo (1.99+)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# 3. Node.js 22.12+ (qua Homebrew hoặc nodejs.org)
brew install node@22

# 4. Laravel CLI (đặt binary vào ~/.laravel/bin)
curl -fsSL https://laravel.com/install.sh | sh

# 5. Lệnh saola và trình biên dịch rust-saoc
cargo install saola-compiler
```

- **Nếu build Apple Native (iOS & macOS)**: cài thêm **Xcode** từ App Store.
- **Nếu build Android**: cài thêm **JDK 17/21** (`brew install openjdk@21`) và **Android Studio / SDK + NDK** (`ANDROID_HOME`, `NDK_HOME`).

### Windows (PowerShell)

```powershell
# 1. Microsoft C++ Build Tools (chọn workload "Desktop development with C++")
winget install Microsoft.VisualStudio.2022.BuildTools

# 2. Rust & Cargo (1.99+)
winget install Rustlang.Rustup

# 3. Node.js 22.12+
winget install OpenJS.NodeJS.LTS

# 4. Laravel CLI (cần Git Bash / curl hoặc PowerShell installer)
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

Mở lại cửa sổ terminal mới để `PATH` có hiệu lực, sau đó cài lệnh `saola` (kèm trình biên dịch):

```powershell
cargo install saola-compiler
```

- **Nếu build Desktop Tauri**: Windows 10/11 đã có sẵn **WebView2** (hoặc cài qua `winget install Microsoft.EdgeWebView2Runtime`).
- **Nếu build Android**: cài **JDK 17/21** và **Android Studio / SDK + NDK**, khai báo `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`.

### Linux (Ubuntu / Debian)

```bash
# 1. Thư viện build C & OpenSSL cho Rust
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev curl git

# 2. Rust & Cargo (1.99+)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# 3. Node.js 22.12+
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -
sudo apt install -y nodejs

# 4. Laravel CLI (đặt binary vào ~/.laravel/bin)
curl -fsSL https://laravel.com/install.sh | sh

# 5. Lệnh saola và trình biên dịch rust-saoc
cargo install saola-compiler
```

- **Nếu build Desktop Tauri trên Linux**: cài thêm WebKitGTK & GTK:
  ```bash
  sudo apt install -y libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev
  ```
- **Nếu build Android**: cài **JDK 17/21** và **Android SDK + NDK** (`JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`).

### Kiểm tra nhanh môi trường & cài VS Code Extension

Mở terminal mới và kiểm tra đủ 5 lệnh sau đều chạy được:

```bash
rustc --version      # >= 1.99.0
node --version       # >= v22.12.0
laravel --version    # Laravel CLI
rust-saoc --version  # trình biên dịch
saola --version      # lệnh saola
```

> Lệnh `saola` dùng đúng `@saolabs/builder` mà từng dự án khoá trong `package.json`. Nếu máy còn bản `saola` cài bằng npm từ trước, gỡ bằng `npm uninstall -g @saolabs/builder`. Ở nơi không cài được `saola` thì viết `cargo run -- saola:install` thay cho `saola install`, tương tự với các lệnh khác: xem [Tham chiếu CLI](cli-reference). Đừng dùng `npx saola`: gói npm tên `saola` không thuộc dự án này.

Khuyến nghị cài extension **[Saola for VS Code](https://marketplace.visualstudio.com/items?itemName=saolabs.saola-language-support)**:

```bash
code --install-extension saolabs.saola-language-support
```

---

## Bước nền tảng (dùng chung cho mọi nhu cầu)

### 1. Tạo dự án

```bash
saola new my-app
cd my-app
```

Lệnh này tạo dự án Laravel for Rust, thêm `saola-kit`, đăng ký provider và chạy luôn `saola install` của bước 2.

Muốn tự làm từng bước, hoặc thêm Saola vào dự án đã có:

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
saola install
```

Lệnh này tạo `src/saola.rs`, các context mặc định, view `.sao` mẫu và `resources/views/_system/app.html`. Lệnh cũng ghi điểm vào phía trình duyệt `resources/js/web.ts` và `vite.saola.ts`, thêm cả hai vào `vite.config.ts` của bộ khung, và cài `SameOrigin` để từ chối request ghi do website khác gửi. Tệp đã có được giữ nguyên.

- Nếu dùng Claude Code, Codex hay Cursor, chạy thêm `saola agents`: xem [Làm việc với AI coding agent](ai-agents).
- Nếu dự án dùng session hoặc bảng trong database, cấu hình `DATABASE_URL` trong `.env` rồi chạy:
  ```bash
  cargo run -- migrate
  ```

Tiếp theo, chọn **1 trong 3 lộ trình** bên dưới theo nhu cầu của bạn.

---

## Lộ trình 1: Chỉ làm Web (SSR + SPA + SEO)

Phù hợp khi bạn chỉ cần website có **MiniJinja SSR**, **hydrate thành SPA**, **chuẩn SEO**, hoặc xuất static SPA. Bạn **không cần** cài `saola-ui`, không cần Tauri, Xcode hay Android SDK, và không cần chạy `saola platform:init`.

### Bước 1: Cài gói frontend Web

```bash
saola add web
```

Lệnh này cài `saola-compiler`, `@saolabs/client`, `@saolabs/builder` và Vite nếu còn thiếu, thêm script npm `build:sao` và `dev:sao`, rồi khai các view render phía server ở `serverViews` trong `sao.config.json` (chưa có tệp thì tạo theo preset `default`). Bạn có thể viết `.sao` bằng HTML/CSS thuần hoặc Tailwind CSS tùy ý.

### Bước 2: Phát triển, rồi build

```bash
npm run dev
```

Lệnh này chạy cùng lúc server, hàng đợi, bộ biên dịch `.sao` và Vite. Lưu một tệp `.sao` là view được biên dịch và trang tự tải lại. Muốn chạy bản production:

```bash
saola build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

Mở địa chỉ server in ra (`http://127.0.0.1:8000`) để xem ứng dụng `.sao` render SSR ngay request đầu và hydrate thành SPA.

---

## Lộ trình 2: Web + App Desktop / Mobile với Tauri (hoặc Electron)

Phù hợp khi bạn muốn đóng gói chính giao diện Web (HTML/CSS/Tailwind hoặc `saola-ui`) thành ứng dụng Desktop (`Windows / macOS / Linux`) hoặc Mobile bằng WebView shell qua `saola dist`. Bạn **vẫn không bắt buộc** cài `saola-ui`.

### Bước 1: Khởi tạo `sao.config.json` (preset `default` hoặc `unified`)

```bash
saola config:init \
  --preset default \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

*(Dùng `--preset unified` nếu muốn Web và Desktop/Mobile dùng chung một context `web`.)*

### Bước 2: Cài đặt Web + Shell đóng gói

- **Dùng Tauri (mặc định)**:
  ```bash
  saola add web native
  # Nếu muốn đóng gói thêm iOS/Android qua Tauri:
  # saola add web native ios android
  ```
  Lệnh sẽ cài `@tauri-apps/cli`, khởi tạo `platforms/tauri/src-tauri` và thiết lập `saola-tauri`: token nằm trong Keychain/Keystore của hệ điều hành, liên kết ngoài và đăng nhập Google mở bằng trình duyệt của người dùng.
- **Hoặc dùng Electron** (chỉ cần Node.js):
  ```bash
  saola app:target main desktop --engine electron
  saola add web electron
  ```

### Bước 3: Build Web và App

```bash
saola build web
saola build desktop
```

Trước khi phát hành, điền địa chỉ server vào `.env.production`: xem [Build & Phát hành](build-release). Xem thêm chi tiết chạy `tauri dev` và đóng gói phát hành tại [Desktop](desktop).

---

## Lộ trình 3: Web + Native thuần (SwiftUI & Jetpack Compose)

Phù hợp khi bạn muốn biên dịch `.sao` thẳng ra **SwiftUI** (iOS/macOS) và **Jetpack Compose** (Android) mà **không dùng WebView**.

### Bước 1: Thêm `saola-ui`

Thêm `saola-ui` để các component `@use saolaui::{ ... }` biên dịch sang Web CSS, SwiftUI và Jetpack Compose:

```bash
cargo add saola-ui
```

### Bước 2: Khởi tạo `sao.config.json` với `--preset native`

```bash
saola config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

Trên Windows và Linux, preset này chọn engine `native`, loại [phần lớn app chưa dùng được](desktop). Hãy chuyển sang Tauri:

```bash
saola app:target main windows --engine tauri
saola app:target main linux --engine tauri
```

Kiểm tra danh sách target đã phân giải:

```bash
saola config:show
```

### Bước 3: Cài phụ thuộc và khởi tạo thư mục nền tảng

```bash
saola add web native ios android
saola platform:init
```

### Bước 4: Build và chạy

```bash
saola build web
cargo run -- serve --host 127.0.0.1 --port 8000
```

Và build từng nền tảng native:

```bash
saola build main:ios
saola build main:android
saola build main:macos
```

---

## Tùy chọn: Thêm `saola-ui` cho dự án Web hoặc Tauri/Electron

Nếu bạn đi theo **Lộ trình 1** hoặc **Lộ trình 2** nhưng muốn dùng các thành phần thích ứng có sẵn (`Theme`, `Scaffold`, `Menu`, `Modal`, `NavBar`...), chỉ cần chạy:

```bash
cargo add saola-ui
```

Sau đó dùng `@use saolaui::{ Theme, Scaffold, Button }` trong view `.sao`; `saola build` sẽ tự động phát hiện và gom CSS của `saola-ui`.
