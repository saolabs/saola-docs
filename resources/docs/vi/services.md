---
title: Services & Giao thức mạng
description: Bộ dịch vụ App.*, giao thức HTTP chuẩn của Saola, tự động mở gói JSON (envelope), luồng SSE trực tiếp, xoay vòng token và bridge .native.ts.
---

# Services & Giao thức mạng

Mọi runtime của Saola (`@saolabs/client`, Tauri/Electron, SwiftUI iOS/macOS và Jetpack Compose Android) đều cài đặt chung một chuẩn `App.*` và giao thức HTTP thống nhất, giúp logic nghiệp vụ viết bằng TypeScript vận hành đồng bộ trên mọi thiết bị.

## Các dịch vụ `App.*` dựng sẵn

| Dịch vụ | Chức năng |
|---|---|
| `App.Http` | Gọi HTTP (`get`, `post`, `put`, `patch`, `delete`, `upload`, `listen`) |
| `App.Router` | Phân giải URL (`href`) và điều hướng (`go`, `navigate`, `replace`, `back`, `current`, guard) |
| `App.Auth` | Khôi phục phiên, thông tin người dùng, xoay vòng access/refresh token, đồng bộ đa tab |
| `App.Store` | Kho RAM phản ứng theo phiên (TTL theo phút) |
| `App.Storage` | Lưu trữ JSON bền vững (TTL theo giây) |
| `App.Event` | Tin nhắn giữa các module không biết nhau |
| `App.Helper` | Tra cứu bản dịch (`trans`, `text`) và các hàm xử lý chuỗi, mảng dùng được cả trong template |
| `App.Logger` | Ghi log có cấu trúc qua console / `os.Logger` / `android.util.Log`, kèm lịch sử 500 dòng |
| `App.Native` | Tính năng thiết bị: tệp, máy ảnh, clipboard, chia sẻ, vị trí, sinh trắc học, thông báo, âm thanh |

> **Tới `@saolabs/client` 1.22.1**, hai dịch vụ còn thiếu trên trình duyệt: `App.Storage` chỉ giữ giá trị trong bộ nhớ nên tải lại trang là mất (cách giữ một thiết lập có ở trang [State & Lưu trữ](state)), và chưa có `App.Logger`, nên script gọi nó sẽ dừng tại đó.

## Giao thức HTTP & Phong bì phản hồi chuẩn

Mọi request từ `App.Http` đều mang theo:

- `X-Sao-Response: json` và `X-Saola-Client: 2`: xin dữ liệu của trang thay cho HTML, theo phong bì bên dưới
- `X-Saola-View-Revision`: phiên bản route và thiết lập mà trang đã tải về
- `Accept-Language: <locale>` và `X-Saola-Language: <scope>;<locale>=<rev>`: ngôn ngữ, và bộ từ điển client đang có
- `Accept: application/json`: ở mọi request ghi dữ liệu, và ở mọi request của app iOS, Android

Khi gọi route trang, server trả phong bì chuẩn được đánh dấu qua `X-Saola-Envelope: 1`:

```json
{
  "data": { "todos": [] },
  "view": "web.modules.todos.index",
  "auth": {
    "version": 1,
    "defaultGuard": "web",
    "guards": { "web": { "user": { "id": "01a2cda1-bff1-7a4f-ae65-485b468d3244", "name": "An" } } }
  },
  "locale": "vi"
}
```

Có thêm `site` khi handler đặt giá trị này.

### Bảo vệ chống ghi đè phiên (`auth.revision`)

Trước khi gửi request, client ghi nhận `auth.revision`. Phản hồi chỉ được phép gọi `auth.sync(response.auth)` nếu đến từ cùng origin (trên iOS và Android là từ `apiUrl`) **và** `auth.revision` chưa đổi trong lúc request đang chạy — loại bỏ triệt để lỗi request chậm ghi đè phiên mới sau khi người dùng vừa đăng nhập hoặc đăng xuất.

## Gọi API & xử lý lỗi validation

```ts
try {
    const res = await App.Http.post(href('api.todos.store'), { title })
    setItems([...items, res.data.todo])
} catch (err: any) {
    setError(err.message ?? 'Gửi yêu cầu thất bại')
}
```

`res.status` là `true` khi HTTP 2xx. Mã lỗi (vd 422) được **ném ra** dưới dạng `Error`: `err.message` là message của server, `err.response.data` còn đủ `errors` từng trường.

Web client bỏ cuộc sau 10 giây; truyền `{ timeout: 30000 }` ở tham số cuối để chờ lâu hơn. Gọi lại cùng địa chỉ với cùng phương thức sẽ huỷ request trước, trừ khi request sau có `{ dedupe: 'parallel' }`.

- **Chế độ Web SSR**: tự gửi cookie phiên cùng origin. Không có token CSRF nào phải gửi: server kiểm request ghi đến từ đâu (xem [Xác thực](auth)).
- **Chế độ `dist` / App Native**: gọi đúng `apiUrl` kèm `Authorization: Bearer <access_token>` và không gửi cookie. Access token còn dưới 30 giây thì được đổi lấy token mới trước khi gửi request. iOS và Android còn đổi token khi gặp `401` rồi gửi lại request đó một lần.
- **Đồng bộ đa tab trên Web SSR**: `AuthTabSync` lắng nghe `BroadcastChannel` và sự kiện focus/visibility của tab; nếu danh tính trên server đã đổi ở tab khác, trang tự reload sạch sẽ.

## Tải tệp lên

Cho người dùng chọn tệp bằng `App.Native`, rồi đưa `name` nhận được cho `App.Http.upload`. Cùng một đoạn mã chạy trên web, iOS và Android:

```ts
async function sendPhoto(): Promise<void> {
    const photo = await App.Native.pickImage()
    if (!photo.ok) return
    const res = await App.Http.upload(href('api.photos.store'), 'photo', photo['name'], { album: 'trip' })
    setPhotos([...photos, res.data.photo])
}
```

Các tham số lần lượt là địa chỉ, tên trường chứa tệp, tên tệp và các trường còn lại.

## Tải tệp về

Viết liên kết tới route `api` gửi tệp đó:

```sao
<a href="{{ href('api.files.download', { id: file.id }) }}" data-nav="false">Tải về</a>
```

Trong trình duyệt, đây là lượt tải bình thường. App SwiftUI và Compose tải tệp bằng phiên đăng nhập của app rồi mở (`saola-native` từ 0.4.12):

| App | Người dùng thấy |
|---|---|
| iOS | Tệp mở ngay trong app, có nút lưu hoặc chia sẻ |
| Android | Tệp gửi dạng `attachment` vào thư mục Tải xuống (Android 10 trở lên), rồi mở bằng app đọc được nó |
| macOS | Tệp gửi dạng `attachment` thì hỏi chỗ lưu; tệp khác mở bằng app quen dùng |

Đặt tên tệp trong `Content-Disposition`; tên có dấu viết ở `filename*=UTF-8''…`, không viết ở `filename=`.

Trình duyệt mở liên kết mà không kèm token, nên route cần đăng nhập phải [nhận cả phiên web](auth). Bản Tauri, Electron hoặc bản tĩnh cũng không có phiên: hãy đưa cho liên kết một địa chỉ có chữ ký và hết hạn (`url::temporary_signed_route`).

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

App SwiftUI và Compose làm được nhiều hơn với âm thanh: `playAudio(name, giây)` phát từ giữa tệp, `pauseAudio` và `stopAudio` điều khiển, `audioStatus` trả `playing`, `position` và `duration`, còn `App.Http.download(url, name)` lưu trước một tệp của server thành `name`. Trình duyệt không có các hàm này, và kiểu của `@saolabs/client` tới 1.22.0 chưa khai chúng: hãy gọi `(App.Native as any).pauseAudio()` trong `<script ios macos android setup>`.

## Cập nhật trực tiếp (`listen`)

`App.Http.listen` mở một luồng Server-Sent Events và gọi hàm của bạn với JSON đã phân tích của từng thông điệp. Cách viết này chạy trên web, iOS và Android:

```sao
@state items: any[] = []

<script setup lang="ts">
function addItem(item: any): void {
    setItems([...items, item])
}

function mounted(): void {
    App.Http.listen(href('api.events.stream'), addItem)
}
</script>
```

Mất kết nối thì luồng tự mở lại sau 1 giây, rồi 2, 4… cho tới 15 giây, kèm Bearer token nếu app dùng token.

**iOS và Android** mở luồng khi màn hình hiện ra và đóng khi rời màn hình hoặc app xuống nền. Hãy truyền một hàm của script, nhận một tham số và không `async`, và để script chỉ gồm các hàm: có biến nằm ngoài hàm thì `listen` không chạy (tới `saola-native` 0.4.16).

**Trên trình duyệt**, luồng mở cho tới khi bạn đóng nó, nghe lại cùng địa chỉ, hoặc server trả `401` hay `403`. `listen` trả về hàm để đóng:

```sao
@state items: any[] = []
@cache(false)

<script web setup lang="ts">
let stop: (() => void) | null = null

function mounted(): void {
    stop = App.Http.listen(href('api.events.stream'), (item: any) => setItems([...items, item]))
}

function unmounted(): void {
    stop?.()
}
</script>
```

`@cache(false)` bỏ trang ngay khi người đọc rời đi, nên `unmounted()` chạy liền chứ không đợi tới lúc trang được giữ lại bị dọn.

## Cầu nối riêng theo nền tảng (`.native.ts`)

Nếu một service cần gọi API DOM chỉ có ở trình duyệt (`document`, `window`, `canvas`) hoặc thư viện npm phía web, đặt tệp `<ten>.native.ts` ngay cạnh `<ten>.ts` với cùng chữ ký hàm export:

```text
resources/saola/web/app/services/
├── export-pdf.ts          # Vite đóng gói cho Web & Tauri
└── export-pdf.native.ts   # Bản build iOS, Android và native khác chọn tệp này
```

Khi cần gọi API hệ điều hành sâu hơn bằng Swift/Kotlin, khai báo chữ ký `declare function` kết hợp cặp cầu nối `*.native.swift` / `*.native.kt`.
