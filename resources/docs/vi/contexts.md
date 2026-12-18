---
title: Contexts & Chế độ hiển thị
description: Phân tách các context web, admin, app, mobile và api với ContextSpec, presentation mode, kế thừa context và cấu hình sao.config.json.
---

# Contexts & Chế độ hiển thị

Một **context** đại diện cho một phân khu ứng dụng hoặc API độc lập — ví dụ `web` (trang web SSR công khai), `admin` (trang quản trị), `app` (ứng dụng desktop), `mobile` (ứng dụng di động) hoặc `api` (JSON endpoint).

Mỗi context sở hữu namespace route, thư mục view, chế độ giao diện, chế độ router và xác thực riêng, nhưng cùng chia sẻ nghiệp vụ backend qua các `SaolaModule`.

## Đăng ký context trong `src/saola.rs`

Khai báo context trên `SaolaServiceProvider`:

```rust
use saola_kit::SaolaServiceProvider;
use saola_kit::context::{ContextSpec, ContextTarget};

pub fn provider() -> SaolaServiceProvider {
    SaolaServiceProvider::new()
        .with_context(
            ContextSpec::new("web")
                .with_target(ContextTarget::WebHydrate),
        )
        .with_context(
            ContextSpec::new("admin")
                .with_prefix("/admin")
                .with_guard("admin")
                .with_target(ContextTarget::WebHydrate),
        )
        .with_context(
            ContextSpec::new("api")
                .with_prefix("/api")
                .with_target(ContextTarget::Api),
        )
        .with_minijinja_helpers()
}
```

### Các chế độ `ContextTarget`

| `ContextTarget` | Hành vi |
|---|---|
| `WebHydrate` | Trả HTML SSR chuẩn SEO ở lần tải đầu và phong bì JSON (`{ data, view, auth, i18n }`) cho SPA & app native |
| `SpaShell` | Trả HTML khung rỗng trên trình duyệt rồi client tự gọi dữ liệu trang |
| `Api` | Tuyến JSON thuần không render view |

Bạn cũng có thể gắn domain/subdomain riêng (`.with_domain("admin.example.com")`) để `href()` tự động sinh URL đầy đủ khi liên kết chéo giữa các context.

## Presentation mode & cấu trúc thư mục

Mỗi context nằm dưới `resources/saola/{context}/` theo một trong ba chế độ:

1. **`standalone` (View trực tiếp — mặc định cho `app`, `mobile`, `admin` và `web` một giao diện)**:

   ```text
   resources/saola/{context}/
   ├── app/                  # Helper, store, service TypeScript
   ├── assets/css/app.css    # Tự động quét bởi sao-dist & rust-saoc
   └── views/
       ├── components/
       ├── layouts/
       └── modules/
   ```

2. **`theme` (Website nhiều giao diện)**:

   ```text
   resources/saola/web/
   ├── app/
   └── themes/{theme}/
       ├── app/
       ├── assets/css/app.css
       └── views/modules/...
   ```

3. **`admin-theme` (Theme do quản trị viên đổi lúc chạy)**: nạp theo `theme.manifest.json` và externalize `@saolabs/client` khỏi gói theme để chia sẻ cùng một runtime.

> Luôn đặt CSS bên trong `assets/css/`, không đặt tệp `.css` rời ngay ngoài `resources/saola/{context}/` hay `themes/{theme}/` để `sao-dist` và `rust-saoc native-build` tự động phát hiện.

## Kế thừa context (`--extends`)

Một context có thể kế thừa context khác (`mobile --extends app`): mọi view, component hay layout không bị ghi đè trong `mobile` sẽ tự lấy từ `app`. Cách này giúp tái sử dụng tối đa nhưng vẫn tùy biến được màn hình riêng khi cần.

## Ánh xạ context ra sản phẩm trong `sao.config.json`

`sao.config.json` nối các context với từng app phát hành (`apps`) và từng đích (`web`, `desktop`, `macos`, `windows`, `linux`, `mobile`, `ios`, `android`):

```sh
# Khởi tạo sao.config.json theo preset
cargo run -- saola:config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

| Preset | Các context tạo ra | Ánh xạ đích mặc định |
|---|---|---|
| `native` | `web`, `app` | Web SSR + SwiftUI (iOS/macOS), Compose (Android), desktop Rust (Windows/Linux) |
| `default` | `web` (`theme`), `app` (`standalone`) | `web -> ssr`, `desktop -> app (tauri)`, `mobile -> app (tauri)` |
| `unified` | `web` (`theme`) | Web SSR, Desktop Tauri và Mobile Tauri cùng dùng chung context `web` |
| `split-mobile` | `web`, `app`, `mobile` (`extends app`) | Tách riêng context cho desktop và mobile |
| `per-platform` | `web`, `desktop`, `ios`, `android` | Mỗi nền tảng một context độc lập |
| `multi-app` | `web`, `app`, `admin`, `admin_mobile` | Hai app riêng biệt (`user` và `admin`) với bundle ID và guard riêng |

### Các lệnh CLI quản lý context & target

```sh
# Thêm context mới kèm khung thư mục chuẩn
cargo run -- saola:context:add admin --mode standalone --mkdir

# Thêm một sản phẩm app mới (ví dụ app quản trị)
cargo run -- saola:app:add admin --title "My Admin" --id com.example.admin --context admin --guard admin

# Đổi engine riêng cho một target
cargo run -- saola:app:target main ios --context web --engine swiftui

# Xem bảng tổng hợp đích build đã phân giải
cargo run -- saola:config:show
```

### Quy tắc kế thừa & mặc định khóa cứng

- **Tìm context**: `macos`/`windows`/`linux` → `desktop` → `app.context` → (`app` hoặc `web`); `ios`/`android` → `mobile` → `app.context` → (`app` hoặc `web`).
- **Chế độ xác thực**: `web (ssr)` mặc định dùng `cookie` (session HttpOnly + CSRF); mọi đích đóng gói và native (`desktop`, `mobile`, `ios`, `android`, `macos`, `windows`, `linux`, `web (spa)`) mặc định dùng `bearer`.

### Bước tiếp theo

Xem cách tổ chức tính năng theo module gắn vào từng context ở [Kiến trúc Modular](modular) và [Module & Trang](modules-and-pages).
