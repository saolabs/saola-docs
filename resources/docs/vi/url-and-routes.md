---
title: Luật URL, tên route & origin
description: Bộ luật bắt buộc cấm viết cứng đường dẫn trong view, chuẩn đặt tên route theo context và cơ chế phân giải origin bản dist/native.
---

# Luật URL, tên route & origin

Tiền tố URL, slug đa ngôn ngữ, subdomain và origin API của bản đóng gói thuộc về **tầng route**, không bao giờ nằm trong view `.sao`. Giữ đúng chuẩn URL cho phép một bộ view chạy mượt từ Web SSR, thư mục con, subdomain, app Tauri (hash router) đến app native SwiftUI / Compose.

## 1. Ba luật bắt buộc

1. **View `.sao` và script view không bao giờ viết đường dẫn nội bộ.**
   Mọi `<a href>`, `<form action>`, điều hướng và lời gọi API đều đi qua `href(name, params)`, `App.Router.href(name, params)` hoặc `App.Router.go(name, params)`:

   ```sao
   {{-- Sai --}}
   <a href="/todos">Việc cần làm</a>
   <button @click(App.Http.get('/api/todos'))>Tải</button>

   {{-- Đúng --}}
   <a href="{{ href('web.todos.index') }}">Việc cần làm</a>
   <button @click(App.Http.get(App.Router.href('api.todos.index')))>Tải</button>
   ```

2. **Mọi route phải có tên (`<context>.<module>.<hành-động>`).**
   Ngoại lệ duy nhất là route `api` không bao giờ được view gọi. Mọi route ngoài `api` thiếu `.name(...)` sẽ làm `SaolaServiceProvider` báo lỗi `ContextError::UnnamedRoutes` ngay khi dựng `RouteIndex`.
3. **Tên route là hợp đồng, URL thì không.**
   Không tự nối chuỗi `'/api/todos/' + id`. Luôn truyền object tham số để hệ thống thế segment và encode an toàn:

   ```ts
   App.Router.href('api.todos.update', { id: todo.id })
   ```

### Ngoại lệ có chủ đích (`sao-allow-url`)

Nếu bắt buộc giữ một đường dẫn cố định đặc biệt, thêm `sao-allow-url` trên đúng dòng đó và nêu rõ lý do khi review:

```html
<a href="/legacy-callback" sao-allow-url>Callback cũ</a>
```

## 2. `href()` trả về gì theo từng môi trường?

| Tình huống | Kết quả |
|---|---|
| Web SSR / dev, cùng context | Đường dẫn tương đối (`/todos`) |
| Web SSR / dev, khác context hoặc subdomain | URL đầy đủ theo domain khai báo trên `ContextSpec` |
| Bản `dist` / app native, cùng context | Đường dẫn tương đối (do history/hash hoặc `SaolaRouter` xử lý) |
| Bản `dist` / app native, tới `api` hoặc context khác | URL đầy đủ (`productionUrl` / `apiUrl` + đường dẫn) |
| Truyền thêm `{ absolute: true }` | Luôn kèm origin đầy đủ |

## 3. Cấu hình origin không chạm vào view

Khai báo `productionUrl` và `apiUrl` qua `sao.config.json` hoặc biến môi trường:

```json
{
  "dist": {
    "contexts": {
      "web": {
        "productionUrl": "https://app.example.com",
        "apiUrl": "https://api.example.com"
      }
    }
  }
}
```

- `SAOLA_DIST_API_URL`: origin gắn cho mọi lời gọi `href('api.*')` trong bản đóng gói và app native.
- `SAOLA_DIST_PRODUCTION_URL` / `SAOLA_DIST_<CONTEXT>_PRODUCTION_URL`: origin của context SPA khác (tự tạo dạng `https://.../#/path` nếu context đích dùng hash router).

## 4. Kiểm tra tự động khi dựng & đóng gói

- **Kiểm tra tên route (`saola-kit`)**: ném `ContextError::UnnamedRoutes` nếu thiếu `.name(...)` ngoài context `api`.
- **Kiểm tra URL viết cứng (`sao-dist`)**: chạy `builder/src/url-lint.js` quét toàn bộ `.sao` trước khi build; gặp `href="/..."`, `action="/..."`, `navigate('/...')`, hoặc `location.href = '/...'` sẽ dừng build và báo chính xác tệp và dòng.

### Bước tiếp theo

Xem cách `@saolabs/client` chặn click SPA và bảo vệ form trong [Bộ định tuyến](router) và [Kiến trúc Web Client](client-overview).
