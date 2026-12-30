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
| `SAOLA_APPLE_TEAM_ID`, `SAOLA_ANDROID_*` | Khoá ký app, đặt trong `.env`: xem mục "Ký app iOS và Android" bên dưới |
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

## Ký app iOS và Android

App chưa ký thì App Store và Google Play không nhận. Khoá ký điền trong `.env` của dự án. Từ saola-kit 0.9.3, `saola add native`, `saola platform:init` và `saola build` tự thêm các dòng còn thiếu vào `.env` và `.env.example`; dòng đã có thì giữ nguyên.

```dotenv
# .env
SAOLA_APPLE_TEAM_ID=ABCDE12345

SAOLA_ANDROID_KEYSTORE=release.jks
SAOLA_ANDROID_STORE_PASSWORD='mật khẩu tệp khoá'
SAOLA_ANDROID_KEY_ALIAS=upload
SAOLA_ANDROID_KEY_PASSWORD='mật khẩu khoá'
```

| Biến | Lấy ở đâu |
|---|---|
| `SAOLA_APPLE_TEAM_ID` | Tài khoản Apple Developer, mục Membership details trên developer.apple.com. Đăng nhập tài khoản đó trong Xcode để Xcode tự tạo chứng chỉ |
| `SAOLA_ANDROID_KEYSTORE` | Tệp khoá bạn tạo một lần bằng lệnh bên dưới. Đường dẫn tính từ `platforms/android` |
| `SAOLA_ANDROID_STORE_PASSWORD`, `SAOLA_ANDROID_KEY_PASSWORD` | Mật khẩu bạn đặt khi tạo tệp khoá; lệnh bên dưới dùng chung một mật khẩu cho cả hai |
| `SAOLA_ANDROID_KEY_ALIAS` | Tên khoá đặt ở `-alias` |

```bash
cd platforms/android
keytool -genkeypair -v -keystore release.jks -keyalg RSA -keysize 2048 -validity 10000 -alias upload
```

- **Sao lưu tệp khoá và mật khẩu.** Bản cập nhật phải ký bằng đúng khoá đó.
- **Không điền vào `.env.production`**: tệp đó được commit. `.env` và tệp `.jks` đã nằm trong `.gitignore`. Trên CI, đặt các biến này trong phần secrets.
- Để trống thì `--release` vẫn build, nhưng ra bản chưa ký kèm cảnh báo.
- Vẫn dùng được `platforms/android/keystore.properties` (được ưu tiên hơn `.env`) và `platforms/apple/Signing.xcconfig` (`.env` được ưu tiên hơn).

Tệp nộp lên store:

| Store | Lệnh | Tệp |
|---|---|---|
| Google Play | `saola build main:android --release` | `build/android/<App>.aab` |
| App Store | `saola build main:ios --device --release` | `build/ios/<App>.ipa` |

Trước lần nộp đầu, đổi `id` khỏi `com.example.…`: Google Play không nhận tên đó, và `id` không đổi được sau khi phát hành. Mỗi lần nộp bản mới, tăng `versionCode` trong `platforms/android/app/build.gradle.kts` và `CURRENT_PROJECT_VERSION` trong `platforms/apple/Config.xcconfig`.

## Danh sách kiểm tra trước khi phát hành

1. Chạy `saola check`: cú pháp, API chỉ có trên web và kiểu của mọi tệp `.sao`, `.ts`.
2. Chạy `npm run build:sao -- --check`: view đã biên dịch và commit khớp với nguồn.
3. Đảm bảo không còn đường dẫn nội bộ viết cứng trong `.sao` (các bản build app sẽ từ chối nếu thiếu chú thích cho phép).
4. Xác nhận `cargo test` chạy xanh toàn bộ module Rust và bài kiểm thử SSR của ứng dụng.
5. Với app native, chạy `saola build main:ios --codegen-only` và `saola build main:android --codegen-only` rồi đọc cảnh báo: không view nào được báo `UNSUPPORTED`.
6. Kiểm thử giao diện web ở cả màn rộng (`>= 900px`) và màn hẹp (`390px`), đối chiếu với app iOS/Android thật.
