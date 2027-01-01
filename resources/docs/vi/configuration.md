---
title: Cấu hình & Build
description: Context, app, target, engine và chế độ trình bày; sinh cấu hình bằng CLI và kiểm tra bằng saola config:show.
---

# Tạo cấu hình và build

Một tệp `sao.config.json` điều khiển mọi nền tảng. Nó tách **context** (mã giao diện, asset, route, bản dịch) khỏi **app** (bundle id, context cho từng target, engine, thư mục đầu ra).

## Từ dự án mới đến bản web chạy được

Sau khi [cài đặt](installation) `saola-kit`, chạy lần lượt. Máy cần có database mà `.env` trỏ tới (bộ khung Laravel dùng PostgreSQL); chạy `cargo run -- migrate` trước khi `serve`.

```bash
saola install
```

```bash
saola config:init --preset default --name "Notes" --id com.example.notes
```

```bash
saola config:show
```

`saola config:show` in ra cấu hình đã phân giải:

```text
TARGET        CONTEXT  ENGINE  ID                 PLATFORM_DIR     OUT_DIR      AUTH    SERVER
main:web      web      ssr     com.example.notes  platforms/web    build        cookie  -
main:desktop  app      tauri   com.example.notes  platforms/tauri  build/tauri  bearer  http://127.0.0.1:8000
main:mobile   app      tauri   com.example.notes  platforms/tauri  build/tauri  bearer  http://127.0.0.1:8000
```

Cột SERVER là địa chỉ mà từng app sẽ gọi. `saola config:show --release` cho biết địa chỉ của bản phát hành.

```bash
saola add web
```

```bash
npm run dev
```

`npm run dev` chạy ứng dụng và biên dịch tệp `.sao` mỗi khi bạn lưu. `saola build web` tạo bản production trong `public/build`.

> Dự án tạo bằng `saola-kit` cũ hơn 0.9 vẫn để script và stylesheet ở `public/saola/web`. Cách đó còn build được; ở dự án đó, chạy `saola build web` sau mỗi lần sửa.

## Chọn preset

`saola config:init` ghi `apps` và `defaults` theo một trong sáu kiểu:

| `--preset` | Kết quả |
|---|---|
| `default` | Web SSR dùng context `web`; desktop và mobile dùng chung context `app`, engine Tauri |
| `unified` | Mọi nền tảng dùng context `web` |
| `split-mobile` | Desktop dùng `app`, mobile dùng `mobile` |
| `per-platform` | Desktop, iOS, Android mỗi nơi một context |
| `native` | Giao diện native: SwiftUI (macOS, iOS) và Compose (Android). Windows và Linux dùng [engine `native`](desktop) còn sơ khai |
| `multi-app` | Hai app `user` và `admin`, bundle id riêng; web admin là SPA |

Cờ khác: `--api-url` (địa chỉ API của bản đóng gói), `--force` (ghi đè context trùng tên), `--config` (đường dẫn tệp khác), `-n` (không hỏi).

## Tệp được tạo ra

Rút gọn từ preset `default` (`…` là phần lược bớt):

```json
{
  "paths": { "resources": "resources/saola", "platforms": "platforms", "build": "build", "…": "…" },
  "defaults": {
    "apiUrl": "${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}",
    "desktop": { "engine": "tauri" },
    "mobile": { "engine": "tauri" },
    "auth": { "mode": "bearer", "endpoints": { "login": "/api/auth/token", "…": "…" } }
  },
  "contexts": {
    "web": { "views": { "web": "web/views" }, "router": { "mode": "history" }, "…": "…" },
    "app": { "views": { "app": "app/views" }, "router": { "mode": "hash" }, "…": "…" }
  },
  "apps": {
    "main": {
      "name": "Notes",
      "id": "com.example.notes",
      "context": "app",
      "targets": { "web": "web", "desktop": true, "mobile": true }
    }
  }
}
```

Thường chỉ sửa tay `name`, `id`, `apiUrl`. `apiUrl` nhận `${BIẾN:-mặc định}`. Khi phát hành, ghi địa chỉ server thật vào `.env.production` do `saola config:init` tạo sẵn:

```dotenv
SAOLA_DIST_API_URL=https://api.example.com
```

`saola build --release` đọc tệp này cho mọi đích và dừng lại nếu app sẽ gọi `localhost`.

`serverViews` khai các view do server render, mỗi context một mục. `saola compile` ghi template vào `resources/views/<context>` và module cho trình duyệt vào `resources/js/saola/<context>`. Commit cả hai thư mục để server chạy không cần Node, và không sửa tay các tệp đó.

## Thêm context, app, target

| Muốn | Lệnh |
|---|---|
| Thêm context | `saola context:add admin --mode standalone --mkdir` |
| Thêm một app | `saola app:add admin --id com.example.admin --context admin --guard admin` |
| Đổi engine của một nền tảng | `saola app:target main ios --engine swiftui` |
| Tắt một nền tảng | `saola app:target main desktop --disable` |

Sửa xong chạy lại `saola config:show`.

## Build các nền tảng khác

| Muốn | Lệnh |
|---|---|
| Cài khung native (làm trước khi build app) | `saola add native` |
| Tạo tệp dự án còn thiếu (không ghi đè tệp bạn sửa) | `saola platform:init` |
| Bộ cài desktop | `saola build main:desktop --release` |
| App iOS cho simulator (engine `swiftui`) | `saola build main:ios` |
| `.ipa` cho máy thật (engine `swiftui`) | `saola build main:ios --device --release` |
| App Android | `saola build main:android --release` |
| Mọi target đang bật | `saola build all --release` |
| Sinh workflow GitHub Actions dựng bộ cài | `saola ci:init` |

Mỗi hệ điều hành desktop phải build trên chính nó; iOS cần macOS và Xcode; Android cần JDK và Android SDK.

## Target kế thừa thế nào

| Target | Lấy từ | Engine mặc định |
|---|---|---|
| `web` | context `web` | SSR (`{ "context": "admin", "mode": "spa" }` cho bảng quản trị tĩnh) |
| `macos`, `windows`, `linux` | `desktop` → context của app | `tauri` |
| `ios`, `android` | `mobile` → context của app | `tauri` |

Context mặc định của app là `app`; chỉ rơi về `web` khi không có context `app`. Web SSR xác thực bằng cookie, các target còn lại dùng Bearer.

## Chế độ trình bày của context

| Chế độ | Bố cục dưới `resources/saola/<context>/` | Dùng khi |
|---|---|---|
| `standalone` | `app/`, `assets/css/app.css`, `views/` | Mặc định: mobile, desktop, admin, web một giao diện |
| `theme` | thêm `themes/<theme>/{app,assets,views,lang}`; chọn bằng cấu hình hoặc `SAOLA_<CONTEXT>_THEME` | Vài giao diện đổi lúc build/deploy |
| `admin-theme` | theme có `theme.manifest.json` | Quản trị viên đổi theme lúc chạy |

CSS luôn nằm trong `assets/css/app.css`; công cụ build tự nhận, không cần khai trong cấu hình.

```bash
saola context:add store --mode theme --theme aurora --mkdir
```

## Nhiều app

```bash
saola app:add admin --title "Acme Admin" --id com.acme.admin --context admin --guard admin
```

Với từ hai app trở lên, mỗi app có `platforms/<app>/...`, `build/<app>/...` và **bundle id riêng**. Không đổi `id` sau khi đã phát hành: người dùng bị đăng xuất và bản cập nhật không còn nối tiếp.

## Ký ứng dụng native

Khoá ký điền trong `.env`; các lệnh `saola` tự thêm sẵn dòng còn thiếu. Cách lấy từng khoá: [Build & Phát hành](build-release).

| Thư mục | Tệp khoá thay cho `.env` (đã gitignore) | Biến trong `.env` hoặc CI |
|---|---|---|
| `platforms/apple` | `Signing.xcconfig`, chép từ `Signing.example.xcconfig` | `SAOLA_APPLE_TEAM_ID`, `SAOLA_SIGN_IDENTITY`, `SAOLA_IOS_PROVISION_PROFILE` |
| `platforms/android` | `keystore.properties`, chép từ `keystore.properties.example` | `SAOLA_ANDROID_KEYSTORE`, `SAOLA_ANDROID_STORE_PASSWORD`, `SAOLA_ANDROID_KEY_ALIAS`, `SAOLA_ANDROID_KEY_PASSWORD` |

Không commit khoá hay mật khẩu. Thiếu khoá thì bản `--release` vẫn build nhưng chưa ký, và có cảnh báo.
