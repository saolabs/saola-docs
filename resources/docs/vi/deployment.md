---
title: Triển khai Production & CI/CD
description: Tạo workflow GitHub Actions đa hệ điều hành với saola ci:init, đóng gói bản phát hành release, cấu hình biến môi trường và kiểm tra trước khi go-live.
---

# Triển khai Production & CI/CD

Phát hành một hệ thống Saola hoàn chỉnh gồm hai phần: triển khai server Rust (phục vụ SSR HTML + JSON API) và tự động build các gói cài đặt desktop/di động trên nhiều hệ điều hành.

## 1. Tự động tạo pipeline CI/CD (`saola ci:init`)

Sinh tự động workflow GitHub Actions chạy qua `ubuntu-latest`, `macos-latest` và `windows-latest` khớp với các đích đã khai báo trong `sao.config.json`:

```sh
saola ci:init
```

Lệnh tạo `.github/workflows/saola-release.yml` (không ghi đè workflow sẵn có trừ khi thêm `--force`), tự động chia job cho:

- Đóng gói tài nguyên Web (`saola build web --release`)
- Native macOS & iOS SwiftUI (`macos-latest`)
- Android Jetpack Compose (`ubuntu-latest` / JDK 21 + Android SDK)
- Bộ cài desktop (`tauri` / `electron`) cho cả macOS, Windows và Linux

## 2. Build bản phát hành Release

```sh
# Build mọi đích tương thích với hệ điều hành hiện tại ở chế độ release
saola build all --release

# Build cho thiết bị iOS thật (.ipa); biến chứa tên profile, không phải đường dẫn tệp
SAOLA_APPLE_TEAM_ID=ABCDE12345 SAOLA_IOS_PROVISION_PROFILE="My App Store Profile" \
  saola build main:ios --device --release
```

Địa chỉ mà app sẽ gọi lấy từ `SAOLA_DIST_API_URL` trong `.env.production`. Bản phát hành còn gọi `localhost` sẽ bị dừng. Kiểm trước bằng `saola config:show --release`.

## 3. Triển khai server Rust (SSR + API)

1. **Biên dịch web bundle & binary Rust bản release**:

   ```sh
   npm run build:sao -- --check   # trong CI: view đã commit khớp với nguồn
   saola build web --release      # script và stylesheet nằm trong public/build
   cargo build --release
   ```

   Server cần binary, `public/`, `resources/views/` và `lang/`, không cần Node.

2. **Thiết lập biến môi trường production**:

   ```dotenv
   APP_ENV=production
   APP_URL=https://app.example.com
   DATABASE_URL=postgres://user:pass@db.internal:5432/saola
   SESSION_SECURE_COOKIE=true
   ```

3. **Chạy sau reverse proxy HTTPS**: đặt Nginx, Caddy hoặc Cloudflare trước binary Rust để bật TLS, đảm bảo cookie phiên `HttpOnly; Secure` hoạt động chuẩn và chạy migration Postgres (`cargo run --release -- migrate`).

## 4. Checklist kiểm tra trước khi phát hành

- Toàn bộ route ngoài `api` đã đặt tên đầy đủ (`<context>.<module>.<action>`).
- Không còn đường dẫn nội bộ viết cứng trong `.sao` (bộ kiểm URL khi build app không báo lỗi nào).
- `APP_URL` trên server và `SAOLA_DIST_API_URL` trong `.env.production` trỏ đúng tên miền HTTPS thật.
- Giữ cố định `id` ứng dụng (`com.example.myapp`) sau khi phát hành để không mất dữ liệu Keychain / Keystore của người dùng.
