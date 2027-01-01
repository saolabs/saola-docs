---
title: Kiến trúc dự án & Chuẩn đa nền tảng
description: Cách Laravel for Rust, .sao, Saola UI, @saolabs/client và saola-native phối hợp dưới một chuẩn hành vi thống nhất.
---

# Kiến trúc dự án & Chuẩn đa nền tảng

Saola được thiết kế để một mã nguồn duy nhất biên dịch thành trang web SSR chuẩn SEO, ứng dụng SPA trên trình duyệt, app desktop (Tauri / Electron) và app native thuần (SwiftUI và Jetpack Compose) — không phải duy trì hai bộ giao diện hay logic điều hướng tách rời.

Thay vì dịch máy móc kiểu JavaScript sang Swift hay Kotlin, mỗi nền tảng triển khai **cùng một chuẩn hành vi** bằng cơ chế tự nhiên của chính hệ điều hành đó.

## Các mảnh ghép trong hệ sinh thái

| Gói / Tầng | Vai trò | Đích chạy |
|---|---|---|
| `laravel-rust` + `saola-kit` | Nền tảng HTTP Rust, `SaolaServiceProvider`, `ContextRegistry`, `ModuleRegistry`, MiniJinja SSR, `TokenStore`, CLI (`saola:*`) | Server (`x86_64` / `arm64`) & điều phối build |
| `saola-compiler` (`rust-saoc`) | Biên dịch `.sao` + CSS + TypeScript sang MiniJinja, JS trình duyệt, SwiftUI và Jetpack Compose | Thời điểm biên dịch |
| `saola-ui` | Mỗi component một đặc tả JSON, vẽ bằng web, SwiftUI và Compose (`Scaffold`, `Theme`, `Menu`, `NavBar`, `TopAppBar`, `Icon`, …) | Tùy chọn cho Web/Tauri/Electron; dùng cho SwiftUI và Compose |
| `@saolabs/client` | Runtime SPA trình duyệt: hydrate SSR, nhận DOM marker, reactive signal, router, `HttpService`, `BearerAuthClient` | Web SSR+SPA, Tauri, Electron |
| `saola-native` | Runtime Swift (`SaolaNative`) và Kotlin (`dev.saola.saolanative`): Keychain/Keystore, `SaolaRouter`, `SaolaHttp`, `SaolaAppState` | iOS, macOS, Android (Native thuần) |

## Chọn tầng theo mô hình triển khai

| Mô hình | Tầng sử dụng | Không cần cài |
|---|---|---|
| **Chỉ Web (SSR + SPA + SEO)** | `saola-kit` + `rust-saoc` + `@saolabs/client` | `saola-ui` (tùy chọn), `saola-tauri`, `saola-native` |
| **Web + Tauri / Electron** | Như Web + `saola dist` + `saola-tauri` / `@saolabs/electron` | `saola-ui` (tùy chọn), `saola-native` |
| **Web + Native thuần** | Toàn bộ + `saola-ui` + `saola-native` | `saola-tauri` / Electron (trừ khi dùng song song) |

## Luồng biên dịch hai nhánh

Mọi màn hình bắt đầu từ `resources/saola/{context}/views/modules/<module>/<view>.sao` và rẽ thành hai nhánh ở bước build:

```text
                resources/saola/{ctx}/views/**/*.sao + app.css + *.ts
                                         │
                          rust-saoc / saola build
              ┌──────────────────────────┴──────────────────────────┐
              ▼                                                     ▼
   Nhánh Web & Đóng gói                                    Nhánh Native thuần
  ├─ MiniJinja (.jinja) ──► HTML SSR từ server            ├─ SwiftUI (.swift) ──► App iOS / macOS
  ├─ ESM JS + CSS       ──► Hydrate & SPA trình duyệt     ├─ Compose (.kt)    ──► Android APK / AAB
  └─ saola dist           ──► Tauri / Electron (Bearer)     └─ Rust views (.rs) ──► App desktop native
```

## Bảy nguyên lý bất biến giữa mọi nền tảng

Cả ba runtime giao diện (`@saolabs/client`, SwiftUI `SaolaNative` và Compose `SaolaNative`) đều tuân thủ bảy nguyên lý đồng nhất:

1. **Khởi động & Khôi phục phiên (`Boot & Restore`)**:
   - Đăng ký bảng route (`SaolaRoutes.register`), `apiURL` và màn hình đầu tiên (`SaolaGenerated.boot()` / `App.start()`).
   - `Auth.restore()` đọc cặp token từ kho bảo mật hệ điều hành (Keychain trên Apple, Android Keystore trên Android, SafeStorage trên Tauri/Electron). Nếu access token còn dưới `30s` trước khi hết hạn, client xoay vòng trước qua `/api/auth/refresh`; gặp `401` thì thử lại một lần, nếu refresh bị từ chối thì xóa token về trạng thái khách (`guest`).
2. **Giao thức mạng & Phong bì (`Wire Protocol & Envelope`)**:
   - Request lấy trang gắn header `X-Sao-Response: json` và `X-Saola-Client: 2`, kèm `Accept-Language` và `X-Saola-Language`.
   - Trang trả phong bì chuẩn `{ data, view, auth, locale, site }` (đánh dấu qua `X-Saola-Envelope: 1`).
   - **Rào chắn phiên (`auth.revision`)**: chụp lại `auth.revision` trước khi gửi request; chỉ gọi `auth.sync(response.auth)` khi phản hồi về từ đúng `apiURL` (hoặc same-origin trên web) và `auth.revision` chưa bị đăng nhập/đăng xuất chen ngang.
3. **Router & Canh cổng điều hướng**:
   - Sinh URL từ tên route qua `href(name, params)` (`SaolaRoutes.href`), hỗ trợ tham số `{param}` và tùy chọn `{param?}`.
   - `go(name, params)` mở route theo tên; `navigate()` và `replace()` nhận thêm đường dẫn như `/users/42?tab=posts#bio`.
   - `beforeEach`, `afterEach` và `addNavigationGuard` là của router trên web ([chi tiết](router)). App native có `href`, `go`, `navigate`, `replace`, `back` và `current`.
4. **Phản ứng toàn cục theo chuẩn từng nền tảng**:
   - Web dùng `ReactiveDependency` (`trackDependency` signal).
   - SwiftUI tự chèn `@ObservedObject private var __app = SaolaAppState.shared` khi view đọc auth, i18n hoặc store.
   - Jetpack Compose đọc bộ đếm Snapshot `mutableIntStateOf` (`authRevision`, `localeRevision`, `storeRevision`) trong getter để tự recompose.
5. **Tách biệt 3 tầng lưu trữ**:
   - **Bí mật (`SaolaAuth.store`)**: Keychain (`AfterFirstUnlockThisDeviceOnly`) / Android Keystore AES-GCM / Tauri keychain. Không bao giờ ghi vào `localStorage`, `UserDefaults`, `SharedPreferences` thường hay HTML SSR.
   - **Lưu bền vững (`App.Storage`)**: JSON (`UserDefaults` / `SharedPreferences`) có TTL tính bằng **giây**. Trên trình duyệt, tới `@saolabs/client` 1.22.1, giá trị chỉ nằm trong bộ nhớ ([chi tiết](state)).
   - **RAM phản ứng (`App.Store`)**: chỉ sống trong phiên chạy, TTL tính bằng **phút**, hook `onExpire` và gộp `subscribe` (batch).
6. **Đồng bộ I18n & Header**:
   - Thứ tự fallback, nội suy `:key`/`:KEY`/`:Key` một lượt và số nhiều CLDR được đối chiếu bằng golden vector (`spec/vectors/i18n.json`).
   - Đổi ngôn ngữ cập nhật ngay header `Accept-Language` và `X-Saola-Language` và tự vẽ lại toàn bộ giao diện.
7. **Vòng đời màn hình & Luồng SSE**:
   - `mounted()` chạy qua `ViewController.mounted` (Web), `.task` (SwiftUI) và `LaunchedEffect(Unit)` (Compose).
   - `unmounted()` chạy qua `destroy()`, `.onDisappear` và `DisposableEffect.onDispose`.
   - `App.Http.listen(url, fn)` đọc luồng trực tiếp với cùng phiên đăng nhập như các request khác và tự nối lại (`1s → 15s`). App native đóng luồng cùng màn hình; trên web bạn tự đóng ([chi tiết](services)).

## Mã nguồn của bạn vs mã do compiler sinh

| Thư mục / Tệp | Quyền sở hữu | Có sửa tay không? |
|---|---|---|
| `resources/saola/{ctx}/views/**/*.sao`, `app/`, `assets/css/` | Mã nguồn của bạn | Có |
| `src/modules/**`, `src/saola.rs`, `sao.config.json` | Backend & cấu hình dự án | Có |
| `platforms/apple/Info.plist`, `SaolaNativeApp.swift`, Gradle, `tauri.conf.json` | Sinh lần đầu qua `saola platform:init` | Có (không bị ghi đè trừ khi truyền `--force`) |
| `resources/js/saola/**`, `resources/views/<context>/**`, `public/build/**`, `platforms/*/generated/**` | Mã do `rust-saoc` sinh | **Không** — bị ghi đè mỗi lần build |
