---
title: App Native (SwiftUI & Compose)
description: Cách rust-saoc biên dịch thẳng view .sao, CSS và TypeScript sang SwiftUI và Jetpack Compose không dùng WebView.
---

# App Native (SwiftUI & Compose)

Khác với các giải pháp bọc WebView, Saola biên dịch trực tiếp view `.sao`, CSS và module TypeScript sang **SwiftUI** (iOS & macOS) và **Jetpack Compose** (Android), chạy trên runtime `saola-native` và bộ thành phần `saola-ui`.

## Kiến trúc đường ống biên dịch native

```text
  [ view.sao + app.css + module.ts ]
                   │
                   ▼  rust-saoc native-build
     ┌─────────────┴─────────────┐
     ▼                           ▼
Bộ xuất SwiftUI             Bộ xuất Compose
(*.swift + SaolaUI)         (*.kt + dev.saola.ui)
     │                           │
     ▼                           ▼
SaolaNative (Swift)         saolanative (Kotlin)
- SaolaRouter / Routes      - SaolaRouter / Routes
- SaolaHttp + Keychain      - SaolaHttp + EncryptedPrefs
- jsmod chạy tập con TS     - SaolaPageData + i18n
```

- **Không có WebView**: Bố cục flex/grid CSS được ánh xạ trực tiếp sang `VStack`/`HStack`/`LazyVGrid` của SwiftUI và `Column`/`Row` của Jetpack Compose.
- **Nạp dữ liệu trang tự động**: Các trang có `@await` dùng `SaolaPageData` để vẽ ngay với giá trị mặc định của `@props`, sau đó cập nhật ngay khi `GET <apiUrl><route.path>` trả về.
- **Không sửa tệp trong `platforms/*/generated/`**: Toàn bộ thư mục này bị ghi đè mỗi lần chạy `saola:build`. Mọi chỉnh sửa phải thực hiện ở `.sao`/CSS/TS nguồn, `saola-compiler` hoặc `saola-native`/`saola-ui`.

## Từng bước: build ứng dụng native đầu tiên

### Bước 1: Khai báo đích native trong `sao.config.json`

```json
{
  "apps": {
    "main": {
      "name": "Saola",
      "id": "org.saolabs.docs",
      "context": "web",
      "targets": {
        "macos": { "context": "web", "engine": "swiftui" },
        "ios": { "context": "web", "engine": "swiftui" },
        "android": { "context": "web", "engine": "compose" }
      }
    }
  }
}
```

### Bước 2: Khởi tạo tệp cấu hình nền tảng còn thiếu

```bash
cargo run -- saola:platform:init
```

Lệnh này tạo `platforms/apple/Info.plist`, `platforms/apple/Info.macos.plist`, `platforms/apple/SaolaNativeApp.swift` và cấu hình Gradle trong `platforms/android/` mà không ghi đè tệp bạn đã chỉnh sửa.

### Bước 3: Biên dịch và chạy thử

```bash
# App macOS native (SwiftUI)
cargo run -- saola:build main:macos --no-installer

# iOS Simulator
cargo run -- saola:build main:ios

# Android APK
cargo run -- saola:build main:android
```

Khi phát triển cục bộ cùng mã nguồn `saola-compiler` và `saola-native`:

```bash
SAOLA_COMPILER=$PWD/../.cargo-target/debug/rust-saoc \
SAOLA_NATIVE_DIR=$PWD/../saola-native \
cargo run -- saola:build main:macos --no-installer
```

## Tập HTML, CSS & Script được hỗ trợ

| Nhóm | Hỗ trợ trực tiếp trên Native | Lưu ý / Lối thay thế |
|---|---|---|
| CSS bố cục | `display: flex`, `flex-direction`, `gap`, `align-items`, `justify-content`, `flex: 1`, `display: grid` (`repeat(N, minmax(0, 1fr))`), `margin`, `padding` | Tránh `flex-wrap`, `linear-gradient`, `backdrop-filter`, `position: absolute` cho bố cục chính |
| CSS hiển thị | Màu sắc, `var(--...)`, `@media (prefers-color-scheme: dark)`, `@media (max-width: ...)`, `border`, `border-radius`, kiểu chữ | Dùng viền đồng nhất các cạnh khi đi kèm `border-radius` |
| Thẻ HTML | `div`, `section`, `header`, `footer`, `nav`, `article`, `h1`–`h3`, `p`, `span`, `a`, `button`, `form`, `input`, `textarea`, `select`, `img`, `<svg>` tĩnh | Dùng `saolaui::*` cho `Scaffold`, `Menu`, `NavBar`, `TopAppBar`, `IconButton` |
| Script | Hàm cấp ngoài, `@state`, `@computed`, `App.Router/Http/Auth/Store/Storage/I18n` | Lời gọi DOM (`document`, `window`) bị từ chối trừ khi tách vào `.native.ts` / `.native.sao` |

## Lối riêng cho native (web bỏ qua)

1. **`data-native-model="tenState"`**: Biến phần tử `contenteditable` thành ô nhập nhiều dòng hai chiều gắn với `@state tenState: string`.
2. **`<tên>.native.ts`**: Đặt cạnh `<tên>.ts` với cùng export khi service bọc DOM hoặc thư viện npm chỉ chạy trên trình duyệt.
3. **`<tên>.native.sao`**: Đặt cạnh `<tên>.sao` cho widget phức tạp thuần trình duyệt (trình soạn code, khung PDF, cảnh 3D). Không tách riêng cho layout.

### Bước tiếp theo

Xem quy trình đóng gói phát hành đa nền tảng trong [Build & Phát hành](build-release).
