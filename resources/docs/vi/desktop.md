---
title: Desktop
description: Đóng gói bất kỳ context Saola nào thành ứng dụng desktop bằng Tauri (mặc định) hoặc Electron, giữ token trong keychain của hệ điều hành và cấu hình CORS.
---

# Desktop

Saola cho phép đóng gói bất kỳ context `.sao` nào thành ứng dụng desktop bằng **Tauri** (mặc định) hoặc **Electron**, tái sử dụng nguyên bộ CSS, router và dịch vụ `App.*`. Bạn **không cần cài `saola-ui`** nếu đã dùng HTML/CSS/Tailwind. Trên máy Mac, cùng các view đó còn biên dịch được thành [app SwiftUI](native) không dùng WebView.

## 1. Cấu hình desktop trong `sao.config.json`

```json
{
  "apps": {
    "main": {
      "name": "Saola",
      "id": "org.saolabs.docs",
      "context": "web",
      "targets": {
        "desktop": {
          "context": "web",
          "engine": "tauri"
        }
      }
    }
  }
}
```

Đổi sang Electron bất cứ lúc nào:

```bash
saola app:target main desktop --engine electron
```

## 2. Cài đặt shell & Keychain OS

- **Dùng Tauri (mặc định)**:
  ```bash
  saola add web native
  ```
  Lệnh tự cài `@tauri-apps/cli`, chạy `tauri init` vào `platforms/tauri/src-tauri`, thêm crate `saola-tauri` và ghi phần thiết lập vào `platforms/tauri/src-tauri/src/lib.rs`: token nằm trong Keychain / Credential Manager của OS, liên kết ngoài và đăng nhập mở bằng trình duyệt của người dùng.
- **Dùng Electron**:
  ```bash
  saola add web electron
  ```
  Tạo `platforms/electron/` kèm `main.mjs`, `package.json` và `@saolabs/electron`.

## 3. Cấu hình CORS trên server API

App desktop chạy từ origin riêng nên server API cần cho phép các origin sau trong `src/config/cors.rs`:

| Engine | Origin trên Desktop |
|---|---|
| **Tauri** (macOS / Linux) | `tauri://localhost` |
| **Tauri** (Windows) | `http://tauri.localhost` |
| **Electron** | `app://saola` |

## 4. Chạy thử lúc phát triển & Build phát hành

### Chế độ phát triển (`tauri dev`)

```bash
saola build main:desktop --codegen-only   # gói tĩnh trong build/tauri/<context>
cd platforms/tauri && npx tauri dev
```

Sửa view xong thì chạy lại lệnh đầu.

### Build bộ cài phát hành (`.dmg`, `.msi`, `.AppImage`)

```bash
saola build desktop --release
```

App gọi địa chỉ trong `SAOLA_DIST_API_URL`, đặt ở `.env.production`. Nếu địa chỉ đó là `localhost`, lệnh build sẽ dừng. Gói dùng router hash và `App.Auth` dùng Bearer token.

## 5. Mở liên kết và đăng nhập Google bằng trình duyệt

Trong app Tauri có `saola-tauri` 0.2, liên kết tới website khác mở bằng trình duyệt của người dùng, `App.Native.openUrl(url)` cũng vậy. `href()` tới trang của context khác cho địa chỉ đầy đủ trên website nên cũng mở ở đó.

Google không cho đăng nhập trong WebView, nên `App.Auth.oauth` cũng dùng trình duyệt. Trình duyệt quay lại app qua một URL scheme, do `saola add native` đăng ký trong `tauri.conf.json`:

```json
{ "plugins": { "deep-link": { "desktop": { "schemes": ["myapp"] } } } }
```

Phần view và phần server nằm ở trang [Xác thực](auth). Scheme chỉ tới được app đã cài, không tới được `tauri dev`.

App tạo từ trước cần chạy `cargo add saola-tauri@0.2` trong `platforms/tauri/src-tauri`, thêm mục `plugins` ở trên, và mở đầu `src/lib.rs` như sau:

```rust
saola_tauri::browser(tauri::Builder::default())
    .invoke_handler(tauri::generate_handler![
        saola_tauri::secure_get,
        saola_tauri::secure_set,
        saola_tauri::secure_delete,
        saola_tauri::open_url,
        saola_tauri::sign_in,
    ])
```

Phần này đã chạy thật trên macOS. Mã cho Windows và Linux chưa được thử trên máy thật.

### Gói cài trên Linux

- Tên app có dấu làm hỏng gói `.deb`. Đặt `productName` không dấu trong `platforms/tauri/src-tauri/tauri.linux.conf.json`.
- AppImage không đăng ký URL scheme, nên sau khi đăng nhập trình duyệt không quay lại app được.

## 6. Windows và Linux không dùng WebView

Engine `native` vẽ view bằng GTK 4 trên Linux và WinUI 3 trên Windows. Phần này còn sơ khai, phần lớn app chưa dùng được:

- View dùng được layout, nhưng component con, `saola-ui`, `trans()`, tệp `.ts` import vào, `<select>`, `<textarea>`, `<table>` và `<svg>` làm build dừng với `UNSUPPORTED`.
- Script gọi được `href`, `go`, `App.Auth`, `App.Http` và `App.Native`, nhưng không có `App.Store`, `App.Storage` hay `App.Event`.
- Bản GTK đã chạy thật trên Linux. Bản WinUI biên dịch được nhưng chưa từng chạy trên Windows.

`saola config:init --preset native` chọn engine này cho cả hai hệ. Muốn phát hành ngay, hãy chuyển chúng sang Tauri:

```bash
saola app:target main windows --engine tauri
saola app:target main linux --engine tauri
```
