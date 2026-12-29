---
title: Services & Giao thức mạng
description: Bộ dịch vụ App.*, giao thức HTTP chuẩn của Saola, tự động mở gói JSON (envelope), luồng SSE trực tiếp, xoay vòng token và bridge .native.ts.
---

# Services & Giao thức mạng

Mọi runtime của Saola (`@saolabs/client`, Tauri/Electron, SwiftUI iOS/macOS và Jetpack Compose Android) đều cài đặt chung một chuẩn `App.*` và giao thức HTTP thống nhất, giúp logic nghiệp vụ viết bằng TypeScript vận hành đồng bộ trên mọi thiết bị.

## Các dịch vụ `App.*` dựng sẵn

| Dịch vụ | Chức năng |
|---|---|
| `App.API.getHttpService()` / `App.Http` | Gọi HTTP theo tên route hoặc URL (`get`, `post`, `put`, `patch`, `delete`, `upload`, `listen`) |
| `App.Router` | Phân giải URL (`href`) và điều hướng (`go`, `navigate`, `replace`, `back`, `current`, guard) |
| `App.Auth` | Khôi phục phiên, thông tin người dùng, xoay vòng access/refresh token, đồng bộ đa tab |
| `App.Store` | Kho RAM phản ứng theo phiên (TTL theo phút) |
| `App.Storage` | Lưu trữ JSON bền vững (TTL theo giây) |
| `App.Event` | Event bus pub/sub nội bộ |
| `App.Helper` | Tra cứu bản dịch (`trans`, `text`) và các hàm xử lý chuỗi, mảng dùng được cả trong template |
| `App.Logger` | Ghi log có cấu trúc qua console / `os.Logger` / `android.util.Log`, kèm lịch sử 500 dòng |
| `App.Native` | Tính năng thiết bị: tệp, máy ảnh, clipboard, chia sẻ, vị trí, sinh trắc học, thông báo, âm thanh |

> **Tới `@saolabs/client` 1.21.0**, hai dịch vụ còn thiếu trên trình duyệt: `App.Storage` chỉ giữ giá trị trong bộ nhớ nên tải lại trang là mất, và chưa có `App.Logger`. Bản kế tiếp có đủ cả hai. Trong lúc chờ, xem cách giữ một thiết lập ở trang [State & Lưu trữ](state).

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
try {
    const res = await App.Http.post(url, { title })
    setItems([...items, res.data.todo])
} catch (err: any) {
    setError(err.message ?? 'Gửi yêu cầu thất bại')
}
```

`res.status` là `true` khi HTTP 2xx. Mã lỗi (vd 422) được **ném ra** dưới dạng `Error`: `err.message` là message của server, `err.response.data` còn đủ `errors` từng trường.

- **Chế độ Web SSR**: tự gửi cookie phiên cùng origin. Không có token CSRF nào phải gửi: server kiểm request ghi đến từ đâu (xem [Xác thực](auth)).
- **Chế độ `dist` / App Native**: gọi đúng `apiUrl` kèm `Authorization: Bearer <access_token>` (`credentials: 'omit'`), tự xoay vòng access token ngắn hạn (`15 phút`) trước khi hết hạn (`30 giây` đệm) bằng refresh token xoay vòng một lần (`30 ngày`) và tự thử lại 1 lần khi gặp `401`.
- **Đồng bộ đa tab trên Web SSR**: `AuthTabSync` lắng nghe `BroadcastChannel` và sự kiện focus/visibility của tab; nếu danh tính trên server đã đổi ở tab khác, trang tự reload sạch sẽ.

## Tải tệp lên

Cho người dùng chọn tệp bằng `App.Native`, rồi đưa `name` nhận được cho `App.Http.upload`. Cùng một đoạn mã chạy trên web, iOS và Android:

```ts
async function sendPhoto(): Promise<void> {
    const photo = await App.Native.pickImage()
    if (!photo.ok) return
    const res = await App.Http.upload(App.Router.href('api.photos.store'), 'photo', photo['name'], { album: 'trip' })
    setPhotos([...photos, res.data.photo])
}
```

Các tham số lần lượt là địa chỉ, tên trường chứa tệp, tên tệp và các trường còn lại.

## Tính năng thiết bị (`App.Native`)

Mọi hàm của `App.Native` đều bất đồng bộ và trả về `{ ok, error, ... }`. Thiết bị không có tính năng đó, hoặc người dùng từ chối quyền, thì nhận `ok: false` chứ không ném lỗi:

```ts
const shared = await App.Native.share('https://example.com')
if (!shared.ok) setMessage(shared.error)
```

| Nhóm | Hàm |
|---|---|
| Tệp | `pickFile`, `pickImage`, `writeFile`, `readFile`, `deleteFile`, `listFiles` |
| Máy ảnh và âm thanh | `capture`, `startRecording`, `stopRecording`, `playAudio`, `speak` |
| Thiết bị | `info`, `status`, `location`, `motion`, `torch`, `vibrate`, `keepAwake`, `authenticate` |
| Chia sẻ | `copy`, `paste`, `share`, `openUrl`, `pickContact`, `notify` |
| Thời gian | `sleep(ms)`, để chờ hoặc hỏi lại định kỳ mà không cần timer |

`App.Native.info()` trả về cả `uuid` mới, `timezone` và `today`. `sleep`, `info` với các trường này và `App.Http.upload` cần `@saolabs/client` từ 1.19.

## Luồng thời gian thực SSE (`listen`)

Đăng ký lắng nghe Server-Sent Events tự động gắn với vòng đời màn hình và trạng thái tiền cảnh/nền của ứng dụng:

```ts
const stop = App.API.getHttpService().listen(
    App.Router.href('api.events.stream'),
    (item) => {
        setItems((prev) => [...prev, item])
    },
)
```

Hàm nhận JSON đã phân tích của từng thông điệp. Khi app xuống nền hoặc ẩn tab, kết nối SSE tự đóng; khi quay lại tiền cảnh, runtime tự kết nối lại (`backoff 1s → 15s`) kèm Bearer token cho `apiURL`.

## Cầu nối riêng theo nền tảng (`.native.ts`)

Nếu một service cần gọi API DOM chỉ có ở trình duyệt (`document`, `window`, `canvas`) hoặc thư viện npm phía web, đặt tệp `<ten>.native.ts` ngay cạnh `<ten>.ts` với cùng chữ ký hàm export:

```text
resources/saola/web/app/services/
├── export-pdf.ts          # Vite đóng gói cho Web & Tauri
└── export-pdf.native.ts   # rust-saoc native-build tự động chọn cho Swift/Kotlin
```

Khi cần gọi API hệ điều hành sâu hơn bằng Swift/Kotlin, khai báo chữ ký `declare function` kết hợp cặp cầu nối `*.native.swift` / `*.native.kt`.
