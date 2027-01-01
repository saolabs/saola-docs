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

### `ContextSpec` khai được những gì

| Phương thức | Tác dụng |
|---|---|
| `.with_prefix("/admin")` | Tiền tố URL của mọi route trong context |
| `.with_hosts(["admin.example.com"])` | Phục vụ context trên domain riêng; `href()` gọi từ context khác khi đó trả về địa chỉ đầy đủ |
| `.with_target(ContextTarget::Api)` | API JSON cho bên gọi có token: nhóm middleware `api` của Laravel, không session, không có trang để đóng gói |
| `.json_only()` | Luôn trả JSON, kể cả lỗi, mà vẫn giữ phiên web: dành cho API mà website và app dùng chung, xem [Xác thực](auth) |
| `.with_as("backoffice")` | Phần đầu của tên route, khi cần khác tên context |
| `.with_priority(10)` | Đăng ký context này trước những context có số nhỏ hơn |
| `.with_links_rule(ContextLinksRule::Private)` | Không đưa tên route của context này vào dữ liệu mà context khác gửi xuống trình duyệt |

`ContextTarget::WebHydrate` là mặc định: HTML do server render ở lần tải đầu, sau đó là phong bì JSON (`{ data, view, auth, locale, site }`) cho SPA và app. `SpaOnly` và `Native` chạy y như vậy trên server; hai giá trị này chỉ nói rõ context dùng cho việc gì.

Ở đây context không có guard riêng. Bảo vệ route bằng middleware hoặc [phân quyền](permissions); `guard` trong `sao.config.json` cho app đóng gói biết nó dùng lối đăng nhập nào.

## Presentation mode & cấu trúc thư mục

Mỗi context nằm dưới `resources/saola/{context}/` theo một trong ba chế độ:

1. **`standalone` (View trực tiếp — mặc định cho `app`, `mobile`, `admin` và `web` một giao diện)**:

   ```text
   resources/saola/{context}/
   ├── app/                  # Helper, store, service TypeScript
   ├── assets/css/app.css    # Tự động quét bởi saola dist & rust-saoc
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

> Luôn đặt CSS bên trong `assets/css/`, không đặt tệp `.css` rời ngay ngoài `resources/saola/{context}/` hay `themes/{theme}/` để `saola dist` và `rust-saoc native-build` tự động phát hiện.

## Kế thừa context (`--extends`)

Một context có thể kế thừa context khác (`mobile --extends app`): mọi view, component hay layout không bị ghi đè trong `mobile` sẽ tự lấy từ `app`. Cách này giúp tái sử dụng tối đa nhưng vẫn tùy biến được màn hình riêng khi cần.

Mã mà nhiều context dùng chung nhưng không kế thừa nhau thì đặt ở `resources/saola/_common/` và nhập bằng `@common/…`.

## Ánh xạ context ra sản phẩm trong `sao.config.json`

`sao.config.json` nối các context với từng app phát hành (`apps`) và từng đích (`web`, `desktop`, `macos`, `windows`, `linux`, `mobile`, `ios`, `android`):

```sh
# Khởi tạo sao.config.json theo preset
saola config:init \
  --preset native \
  --name "My App" \
  --id com.example.myapp \
  --api-url '${SAOLA_DIST_API_URL:-http://127.0.0.1:8000}'
```

| Preset | Các context tạo ra | Ánh xạ đích mặc định |
|---|---|---|
| `native` | `web`, `app` | Web SSR, SwiftUI (iOS/macOS), Compose (Android), và [engine `native`](desktop) còn sơ khai trên Windows/Linux |
| `default` | `web`, `app` | `web -> ssr`, `desktop -> app (tauri)`, `mobile -> app (tauri)` |
| `unified` | `web` | Web SSR, Desktop Tauri và Mobile Tauri cùng dùng chung context `web` |
| `split-mobile` | `web`, `app`, `mobile` (`extends app`) | Tách riêng context cho desktop và mobile |
| `per-platform` | `web`, `desktop`, `ios`, `android` | Mỗi nền tảng một context độc lập |
| `multi-app` | `web`, `app`, `mobile` (`extends app`), `admin`, `admin_mobile` (`extends admin`) | Hai app riêng biệt với bundle ID và guard riêng |

Preset nào cũng tạo context kiểu `standalone`; muốn một context thành `theme` thì ghi lại mục của nó bằng `saola context:add web --mode theme --theme aurora --force`.

### Các lệnh CLI quản lý context & target

```sh
# Thêm context mới kèm khung thư mục chuẩn
saola context:add admin --mode standalone --mkdir

# Thêm một sản phẩm app mới (ví dụ app quản trị)
saola app:add admin --title "My Admin" --id com.example.admin --context admin --guard admin

# Đổi engine riêng cho một target
saola app:target main ios --context web --engine swiftui

# Xem bảng tổng hợp đích build đã phân giải
saola config:show
```

### Quy tắc kế thừa & mặc định khóa cứng

- **Tìm context**: `macos`/`windows`/`linux` → `desktop` → `app.context` → (`app` hoặc `web`); `ios`/`android` → `mobile` → `app.context` → (`app` hoặc `web`).
- **Chế độ xác thực**: `web (ssr)` mặc định dùng `cookie` (session HttpOnly); mọi đích đóng gói và native (`desktop`, `mobile`, `ios`, `android`, `macos`, `windows`, `linux`, `web (spa)`) mặc định dùng `bearer`.
