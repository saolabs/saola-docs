---
title: Services & Giao thức mạng
description: Bộ dịch vụ App.*, giao thức HTTP chuẩn của Saola, tự động mở gói JSON (envelope), luồng SSE trực tiếp, xoay vòng token và bridge .native.ts.
---

# Services & Giao thức mạng

Mọi runtime của Saola (`@saolabs/client`, Tauri/Electron, SwiftUI iOS/macOS và Jetpack Compose Android) đều cài đặt chung một chuẩn `App.*` và giao thức HTTP thống nhất, giúp logic nghiệp vụ viết bằng TypeScript vận hành đồng bộ trên mọi thiết bị.

## Các dịch vụ `App.*` dựng sẵn

| Dịch vụ | Chức năng |
|---|---|
| `App.API.getHttpService()` / `App.Http` | Gọi HTTP theo tên route hoặc URL (`get`, `post`, `put`, `patch`, `delete`, `listen`) |
| `App.Router` | Phân giải URL (`href`) và điều hướng (`go`, `replace`, `back`, guard) |
| `App.Auth` | Khôi phục phiên, thông tin người dùng, xoay vòng access/refresh token, đồng bộ đa tab |
| `App.Store` | Kho RAM phản ứng theo phiên (TTL theo phút) |
| `App.Storage` | Lưu trữ JSON bền vững (TTL theo giây) |
| `App.Event` | Event bus pub/sub nội bộ |
| `App.I18n` | Tra cứu bản dịch (`trans` / `text`), đồng bộ catalog ngôn ngữ |
| `App.Logger` | Log có cấu trúc qua console / `os.Logger` / `android.util.Log` + lịch sử 500 dòng |
| `App.Native` | Tiện ích hệ điều hành (`openUrl`, keychain/clipboard) |

## Giao thức HTTP & Phong bì phản hồi chuẩn

Mọi request từ `App.Http` / `App.API.getHttpService()` tự động gắn các header:

- `Accept: application/json`
- `X-Saola-Client: 2`
- `X-Sao-Response: json`
- `Accept-Language: <locale>` và `X-Saola-Language: <scope>;<locale>=<rev>`

Khi gọi route trang, server trả phong bì chuẩn được đánh dấu qua `X-Saola-Envelope: 1`:

```json
{
  "data": { "todos": [] },
  "view": "web.modules.todos.index",
  "auth": { "user": { "id": 1, "name": "An" } },
  "i18n": { "locale": "vi", "scope": "web:...", "revision": 1797523812 }
}
```

### Bảo vệ chống ghi đè phiên (`auth.revision`)

Trước khi gửi request, client ghi nhận `auth.revision`. Phản hồi chỉ được phép gọi `auth.sync(response.auth)` nếu đến từ `apiURL` (hoặc same-origin trên web) **và** `auth.revision` chưa đổi trong lúc request đang chạy — loại bỏ triệt để lỗi request chậm ghi đè phiên mới sau khi người dùng vừa đăng nhập hoặc đăng xuất.

## Gọi API & xử lý lỗi validation

```ts
const url = App.Router.href('api.todos.store')
const res = await App.Http.post(url, { title })
if (res.ok) {
    setItems([...items, res.data.todo])
} else {
    // Giữ nguyên HTTP status + message & errors từng trường (vd 422 Laravel)
    setError(res.message ?? 'Gửi yêu cầu thất bại')
}
```

- **Chế độ Web SSR**: tự gửi cookie phiên cùng origin kèm CSRF token.
- **Chế độ `dist` / App Native**: gọi đúng `apiUrl` kèm `Authorization: Bearer <access_token>` (`credentials: 'omit'`), tự xoay vòng access token ngắn hạn (`15 phút`) trước khi hết hạn (`30 giây` đệm) bằng refresh token xoay vòng một lần (`30 ngày`) và tự thử lại 1 lần khi gặp `401`.
- **Đồng bộ đa tab trên Web SSR**: `AuthTabSync` lắng nghe `BroadcastChannel` và sự kiện focus/visibility của tab; nếu danh tính trên server đã đổi ở tab khác, trang tự reload sạch sẽ.

## Luồng thời gian thực SSE (`listen`)

Đăng ký lắng nghe Server-Sent Events tự động gắn với vòng đời màn hình và trạng thái tiền cảnh/nền của ứng dụng:

```ts
const stop = App.API.getHttpService().listen(
    App.Router.href('api.events.stream'),
    (event) => {
        setItems((prev) => [...prev, event.data])
    },
)
```

Khi app xuống nền hoặc ẩn tab, kết nối SSE tự đóng; khi quay lại tiền cảnh, runtime tự kết nối lại (`backoff 1s → 15s`) kèm Bearer token cho `apiURL`.

## Cầu nối riêng theo nền tảng (`.native.ts`)

Nếu một service cần gọi API DOM chỉ có ở trình duyệt (`document`, `window`, `canvas`) hoặc thư viện npm phía web, đặt tệp `<ten>.native.ts` ngay cạnh `<ten>.ts` với cùng chữ ký hàm export:

```text
resources/saola/web/app/services/
├── export-pdf.ts          # Vite đóng gói cho Web & Tauri
└── export-pdf.native.ts   # rust-saoc native-build tự động chọn cho Swift/Kotlin
```

Khi cần gọi API hệ điều hành sâu hơn bằng Swift/Kotlin, khai báo chữ ký `declare function` kết hợp cặp cầu nối `*.native.swift` / `*.native.kt`.

### Bước tiếp theo

Tìm hiểu hệ thống đa ngôn ngữ, SEO `hreflang` và đồng bộ catalog trong [Đa ngôn ngữ (i18n)](i18n).
