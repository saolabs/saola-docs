---
title: Kiến trúc Web Client (@saolabs/client)
description: Runtime trình duyệt khởi động thế nào, xuất ra những gì, middleware và guard, plugin, và kiểm thử view đã biên dịch.
---

# Kiến trúc Web Client (`@saolabs/client`)

`@saolabs/client` là runtime TypeScript chạy trên trình duyệt của Saola. Với trang SSR từ server, client tiếp quản DOM sẵn có và gắn hệ thống phản ứng mà không vẽ lại từ đầu; ngay sau đó toàn bộ chuyển trang chạy mượt dạng SPA, hoặc chạy độc lập bên trong gói tĩnh `saola dist` / Tauri / Electron.

## Các entry ESM công khai

`@saolabs/client` phát hành chuẩn ESM thuần với ba entry chính:

| Đường dẫn import | Nội dung |
|---|---|
| `@saolabs/client` | `App`, các tên ngắn `href`, `go`, `text`, `trans`, `defineBundle`, `authMiddleware`, `guestMiddleware`, và các class đứng sau `App` như `Router`, `ViewManager`, `HttpService`, `StorageService`, `LoggerService` |
| `@saolabs/client/plugins` | `createPlugin`, `pluginManager` để mở rộng runtime theo plugin |
| `@saolabs/client/testing` | `mount`, `mountView`, `nextFrame`, `visibleText` cho kiểm thử component trên DOM/`jsdom` |

> Gói cần có DOM: trình duyệt, hoặc `jsdom` khi kiểm thử. Server render bằng MiniJinja trong Rust, không dùng Node.

## Luồng khởi động & vòng đời runtime

Điểm vào `resources/js/web.ts` đăng ký các view đã biên dịch rồi gọi `App.start()`. Sau đó client chạy tuần tự các bước:

1. **Đọc cấu hình khởi động (`APP_CONFIGS`)**:
   - Đọc chế độ ngữ cảnh (`ssr` hoặc `dist`), bảng `routes`, chế độ xác thực (`cookie` hay `bearer` + `apiUrl`), snapshot `i18n` (`scope`, `revision`, `messages`) và metadata hydrate (`data-ref="saola-ssr"`).
2. **Khởi tạo dịch vụ trên `App`**:
   - Khởi tạo `App.Router` (History API trên web hoặc Hash router trên `dist` tĩnh), `App.Http`, `App.Auth`, `App.Helper` (bản dịch), `App.Store`, `App.Storage`, `App.Event` và `App.Native`.
   - Nếu `auth.mode === 'bearer'`: đọc token đã lưu (keychain của hệ thống trong Tauri, `safeStorage` trong Electron, còn lại là bộ nhớ) rồi hỏi server token đó của ai.
   - Nếu `auth.mode === 'cookie'`: bật `AuthTabSync` đồng bộ đăng nhập/đăng xuất giữa các tab qua `BroadcastChannel` và sự kiện focus.
3. **Hydrate hoặc mount màn hình đầu tiên**:
   - Có HTML SSR (`data-server-rendered="true"`): `ViewManager.hydrateView()` khôi phục state và nhận lại marker DOM tại chỗ.
   - Vỏ SPA / bản `dist`: tải dữ liệu trang nếu có `@await` rồi mount class `View` qua `ViewManager`.

## Đảo DOM & chia sẻ runtime giữa các theme

Trình soạn thảo, bản đồ hay thư viện biểu đồ tự dựng các phần tử bên trong khung của nó. Đưa cho nó một phần tử rỗng có `data-sao-preserve-children`:

```sao
@import({ openEditor } from '@web/app/services/editor.web')

<script web setup lang="ts">
let close: (() => void) | null = null

function mounted(): void {
    close = openEditor(document.getElementById('editor'))
}

function unmounted(): void {
    close?.()
}
</script>

<template>
    <div id="editor" data-sao-preserve-children="true"></div>
</template>
```

Mã đụng tới DOM đặt trong tệp tên `*.web.ts`, ở đây là `editor.web.ts`; đặt chỗ khác thì `saola check` báo lỗi. Saola vẫn cập nhật thuộc tính của chính phần tử đó và không đụng vào những gì bên trong. Phần bên trong là của thư viện, nên hãy đóng nó khi view biến mất.

Khi dùng hệ theme tách rời (`theme` / `admin-theme`), hãy externalize `@saolabs/client` trong Vite (`build.rollupOptions.external: ['@saolabs/client']`) để ứng dụng chính và theme dùng chung một thể hiện `App`, `Router` và `Store`.

## Client middleware & navigation guard

Middleware chạy trước khi một trang mở ra, và một định nghĩa dùng được cho nhiều trang. Đặt tên cho nó trong `resources/saola/_common/bootstrap.ts` (cho mọi context) hoặc `resources/saola/web/app/bootstrap.ts` (cho `web`):

```ts
import { authMiddleware, defineBundle, href } from '@saolabs/client'

export default defineBundle({
    name: 'app',
    middleware: {
        aliases: {
            auth: authMiddleware({ redirect: () => href('web.login') }),
            verified: ({ app }) => app.Auth.user()?.['verified'] === true || { redirect: href('web.verify') },
        },
    },
})
```

Sau đó gắn tên vào route trong Rust, sau `.page(...)`: `.client_middleware("auth")`. `guestMiddleware` ngược lại với `authMiddleware`, dành cho trang đăng nhập.

Middleware nhận `{ app, router, to, from, url, signal }` và có thể là hàm `async`:

| Trả về | Client làm gì |
|---|---|
| Không gì cả, hoặc `true` | Mở trang |
| `false` | Ở lại trang hiện tại |
| `{ redirect: địa_chỉ }` | Mở trang kia thay vào đó |

Chữ sau dấu hai chấm được truyền theo: `.client_middleware("role:editor")` gọi `role` với `'editor'` ở tham số thứ hai. Cạnh `aliases`, `global` liệt kê các tên chạy ở mọi trang, `groups` gộp nhiều tên thành một, và `routes` gán theo tên route.

> Middleware giúp người dùng khỏi đi vòng chứ không bảo vệ gì. Màn hình iOS và Android không chạy nó và trình duyệt có thể bỏ qua nó, nên server vẫn phải tự kiểm tra.

Guard chỉ thuộc về một màn hình, ví dụ form có thay đổi chưa lưu, xem ở [Router](router).

## Plugin (`@saolabs/client/plugins`)

```ts
import { HttpService } from '@saolabs/client'
import { createPlugin, pluginManager } from '@saolabs/client/plugins'

const http = new HttpService()

pluginManager
    .register(createPlugin('api-timeout', () => {
        http.setTimeout(5000)
    }))
    .install('api-timeout')
```

## Kiểm thử component đã biên dịch (`@saolabs/client/testing`)

```ts
import { mount, nextFrame } from '@saolabs/client/testing'
import Counter from './compiled/counter.js'

const counter = mount(Counter, { initial: 3 })
counter.container.querySelector('button')?.click()
await nextFrame()
expect(counter.text()).toContain('4')
counter.destroy()
```
