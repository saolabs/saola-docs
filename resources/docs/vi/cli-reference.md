---
title: Tham chiếu CLI
description: Lệnh saola từ đầu đến cuối: kiểm tra, biên dịch, cấu hình, build và phát hành, kèm mọi cờ và biến môi trường.
---

# Tham chiếu CLI

Một lệnh `saola` dùng cho cả dự án. Chạy ở thư mục gốc, nơi có `Cargo.toml` và `sao.config.json`. Lệnh nằm trong `@saolabs/builder` từ bản 1.17:

```bash
npm install -g @saolabs/builder
saola --help
saola --version     # builder và compiler mà dự án này đang dùng
```

Lệnh cài toàn cục sẽ chạy đúng phiên bản dự án khoá trong `package.json`. Không cài toàn cục thì gọi `./node_modules/.bin/saola` hoặc qua script npm. Đừng dùng `npx saola`: gói npm tên `saola` không thuộc dự án này.

## Hai loại lệnh

- `check`, `compile`, `dist`, `web` và `config` là công cụ của builder.
- Mọi tên khác là lệnh của chính ứng dụng, do `saola-kit` cung cấp: `saola build web` chạy `cargo run -- saola:build web`. Dạng dài này luôn dùng được, ví dụ khi dự án mới chưa cài gói npm nào.

> Giữ dấu hai chấm trong `saola config:init` và `saola config:show`. `saola config init` (dấu cách) là công cụ riêng của builder cho dự án Laravel PHP: không ghi `serverViews` và `.env.production` mà dự án Rust cần.

## Lệnh dùng hằng ngày

| Lệnh | Mục đích |
|---|---|
| `npm run dev` | Chạy cùng lúc server, hàng đợi, bộ biên dịch `.sao` và Vite; lưu tệp `.sao` là trang tải lại |
| `saola check [đường_dẫn...]` | Kiểm cú pháp, API chỉ có trên web và kiểu của tệp `.sao`, `.ts`; báo rõ tệp, dòng, cột |
| `saola compile [context]` | Biên dịch view vào `resources/views` và `resources/js/saola` |
| `saola build web` | Build website cho production |
| `saola dist [context]` | Đóng gói view thành tệp tĩnh, cho website tĩnh hoặc app |

### `saola check`

```bash
saola check                        # resources/saola, kèm kiểm kiểu cho app/ và _app/
saola check resources/saola/web    # chỉ thư mục này, có kiểm kiểu
```

| Cờ | Tác dụng |
|---|---|
| `--strict-portable` | Tên chỉ có trên trình duyệt (`document`, `window`...) thành lỗi thay vì cảnh báo |
| `--all` | Liệt kê cả lỗi cũ đã ghi trong baseline |
| `--update-baseline` | Ghi lại `sao-check.baseline.json` sau khi bạn đã sửa tệp |
| `--baseline=<tệp>` | Dùng tệp baseline khác |

Phần kiểm kiểu cần `typescript` từ bản 5 trong dự án. Lệnh kết thúc bằng mã lỗi khi có vấn đề mới, hoặc khi không có gì để kiểm.

### `saola compile`

| Cờ | Tác dụng |
|---|---|
| `--watch` | Biên dịch lại mỗi lần lưu (`npm run dev` đã làm sẵn) |
| `--check` | Không ghi gì; báo lỗi khi đầu ra đã commit cũ hơn nguồn. Dùng trong CI |

Lệnh này chỉ biên dịch view web. Mã cho app native lấy từ `saola build <đích> --codegen-only`.

### `saola dist`

Đóng gói view thành một thư mục tệp tĩnh (HTML, JS, CSS) mở được mà không cần server Rust: một website tĩnh, hoặc phần giao diện nằm trong app Tauri hay Electron. Các tệp này gọi API của bạn qua mạng.

```bash
saola export-dist          # bảng route, cần có trước
saola dist web             # build/web
saola dist web --static    # dist-static/web, mọi trang đã render sẵn thành HTML
saola dist --app main:desktop
```

Với app desktop và mobile, `saola build main:desktop` tự làm cả hai bước rồi build bộ cài, nên hiếm khi phải gọi `saola dist` trực tiếp. Website do server Rust render thì dùng `saola build web`.

## Dựng dự án

### `saola install`

Tạo `src/saola.rs`, các context ban đầu (`web`, `app`, `mobile`, `api`), view `.sao` mẫu, `resources/views/_system/app.html`, điểm vào phía trình duyệt `resources/js/web.ts` cùng `vite.saola.ts`, và phần kiểm tra `SameOrigin`. Lệnh gỡ route `/` mặc định của bộ khung. Tệp có sẵn không bao giờ bị ghi đè.

```bash
saola install
```

### `saola config:init`

Sinh hoặc đặt lại `apps` và `defaults` trong `sao.config.json` theo preset, thêm `serverViews` và tạo `.env.production`:

```bash
saola config:init \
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

### Context, app và target

```bash
# Thêm context mới kèm cây thư mục chuẩn
saola context:add admin --mode standalone --mkdir

# Thêm một app có bundle id riêng
saola app:add admin --title "Acme Admin" --id com.acme.admin --context admin --guard admin

# Đổi một đích của app
saola app:target main ios --context web --engine swiftui
saola app:target main android --context web --engine compose

# In bảng đã phân giải; --release cho biết từng bản phát hành sẽ gọi server nào
saola config:show
saola config:show --release
```

`config:show` còn nhận tên app hoặc đích (`main:ios`) và cờ `--json`.

## Nền tảng & build

| Lệnh | Mục đích |
|---|---|
| `saola add [đích...]` | Cài gói và khung nền tảng (`web`, `native`, `electron`, `ios`, `android`). Không kèm đích thì liệt kê; `--dry-run` xem trước các bước |
| `saola platform:init` | Tạo tệp dự án Xcode, Gradle, Electron còn thiếu; giữ nguyên phần bạn đã sửa |
| `saola build [spec]` | Build `all`, `web`, `desktop`, `ios`, `android`, `macos`, `windows`, `linux` hoặc `<app>:<đích>` |
| `saola dist --app <app>:<đích>` | Chỉ tạo gói tĩnh của app, không đóng gói bộ cài |
| `saola export-dist` | Xuất bảng route và URL liên context ra `storage/saola/dist-runtime.json`; `saola build` tự làm bước này |
| `saola ci:init` | Sinh workflow GitHub Actions dựng bộ cài |
| `saola agents` | Cài hướng dẫn và skill cho [AI coding agent](ai-agents) |

`saola add ios --engine swiftui` và `saola add android --engine compose` chọn engine native thay cho Tauri.

### Cờ của `saola build`

| Cờ | Tác dụng |
|---|---|
| `--release` | Build phát hành; địa chỉ server lấy từ `.env.production` |
| `--codegen-only` | Sinh `.swift`, `.kt` hoặc gói tĩnh mà không chạy Xcode, Gradle hay Tauri |
| `--no-installer` | Build `.app` hoặc binary, bỏ bước đóng `.dmg` hay `.ipa` |
| `--device` | Biên dịch iOS cho máy thật thay vì Simulator; thêm `--release` để tạo archive |
| `--platform <ios hoặc macos>` | Với đích SwiftUI: build cho iOS Simulator hoặc cho macOS |
| `--skip-export` | Dùng lại `storage/saola/dist-runtime.json` hiện có |
| `--config <tệp>` | Dùng tệp cấu hình khác |

## Biến môi trường

| Biến | Tác dụng |
|---|---|
| `SAOLA_DIST_API_URL` | Địa chỉ server gắn vào app. Địa chỉ production đặt trong `.env.production`; giá trị đặt trong shell hoặc CI được ưu tiên |
| `SAOLA_DIST_PRODUCTION_URL` | Địa chỉ website, dùng khi app hoặc site tĩnh trỏ sang context khác |
| `SAOLA_COMPILER` | Đường dẫn tới một bản `rust-saoc` cụ thể |
| `SAOLA_NATIVE_DIR` | Đường dẫn tới bản clone `saola-native` khi build iOS, macOS, Android |

Các biến dùng để ký app nằm ở trang [sao.config.json](configuration).

## Tên cũ

`sao-check`, `sao-compile`, `sao-dist`, `sao-web` và `sao-config` là cùng các công cụ này dưới tên trước đây. Chúng vẫn chạy nên script có sẵn không phải sửa.
