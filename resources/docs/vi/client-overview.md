---
title: Kiến trúc Web Client (@saolabs/client)
description: Kiến trúc runtime trình duyệt TypeScript: các entry ESM, luồng khởi động, standalone mount, plugin, middleware guard và kiểm thử.
---

# Kiến trúc Web Client (`@saolabs/client`)

`@saolabs/client` là runtime TypeScript chạy trên trình duyệt của Saola. Với trang SSR từ server, client tiếp quản DOM sẵn có và gắn hệ thống phản ứng mà không vẽ lại từ đầu; ngay sau đó toàn bộ chuyển trang chạy mượt dạng SPA, hoặc chạy độc lập bên trong gói tĩnh `sao-dist` / Tauri / Electron.

## Các entry ESM công khai

`@saolabs/client` phát hành chuẩn ESM thuần với ba entry chính:

| Đường dẫn import | Nội dung |
|---|---|
| `@saolabs/client` | Core bootstrap, `ViewManager`, `ViewController`, `Router`, `HttpService`, `BearerAuthClient`, `Store`, `Storage`, `I18n`, `Event`, `Logger` |
| `@saolabs/client/plugins` | `createPlugin`, `pluginManager` để mở rộng runtime theo plugin |
| `@saolabs/client/testing` | `mount`, `mountView`, `nextFrame`, `Harness` cho kiểm thử component trên DOM/`jsdom` |

> Package yêu cầu môi trường DOM (`browser` hoặc `jsdom`); việc render SSR trên server do MiniJinja của Rust thực hiện.

## Luồng khởi động & vòng đời runtime

Khi trình duyệt nạp `web.js`, client chạy tuần tự các bước:

1. **Đọc cấu hình khởi động (`APP_CONFIGS`)**:
   - Đọc chế độ ngữ cảnh (`ssr` hoặc `dist`), bảng `routes`, chế độ xác thực (`cookie` hay `bearer` + `apiUrl`), snapshot `i18n` (`scope`, `revision`, `messages`) và metadata hydrate (`data-ref="saola-ssr"`).
2. **Khởi tạo dịch vụ trên `App`**:
   - Khởi tạo `App.Router` (History API trên web hoặc Hash router trên `dist` tĩnh), `App.Http`, `App.Auth`, `App.I18n`, `App.Store`, `App.Storage`, `App.Event` và `App.Logger`.
   - Nếu `auth.mode === 'bearer'`: đọc token từ `KeychainTokenStorage` (Tauri/Electron) hoặc bộ nhớ trước khi render.
   - Nếu `auth.mode === 'cookie'`: bật `AuthTabSync` đồng bộ đăng nhập/đăng xuất giữa các tab qua `BroadcastChannel` và sự kiện focus.
3. **Hydrate hoặc mount màn hình đầu tiên**:
   - Có HTML SSR (`data-server-rendered="true"`): `ViewManager.hydrateView()` khôi phục state và nhận lại marker DOM tại chỗ.
   - Vỏ SPA / bản `dist`: tải dữ liệu trang nếu có `@await` rồi mount class `View` qua `ViewManager`.

## Standalone mount & chia sẻ runtime giữa các theme

Bạn có thể nhúng một component `.sao` đã biên dịch vào bất kỳ vùng DOM nào (DOM island):

```ts
import { mountView } from '@saolabs/client'
import TodoWidget from './compiled/todo-widget.js'

const handle = mountView(TodoWidget, { initial: [] }, '#widget-root')
// Khi hủy vùng nhúng:
handle.destroy()
```

Khi dùng hệ theme tách rời (`theme` / `admin-theme`), hãy externalize `@saolabs/client` trong Vite (`build.rollupOptions.external: ['@saolabs/client']`) để ứng dụng chính và theme dùng chung một thể hiện `App`, `Router` và `Store`.

## Client middleware & navigation guard

Form hoặc view có thể đăng ký guard điều hướng mà không ghi đè `beforeEach` của host:

```ts
<script setup lang="ts">
let removeGuard: (() => void) | null = null

function mounted(): void {
    removeGuard = App.Router.addNavigationGuard((to, from) => {
        if (hasUnsavedChanges) {
            return window.confirm('Bỏ qua thay đổi chưa lưu?')
        }
        return true
    })
}

function unmounted(): void {
    removeGuard?.()
}
</script>
```

Trả về `false` sẽ chặn chuyển màn hình trước khi hủy view hiện tại và tự khôi phục đúng URL trước đó cho cả History lẫn Hash router (kể cả khi bấm nút Back trên trình duyệt).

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

### Bước tiếp theo

Tìm hiểu cơ chế nhận DOM từ HTML của server trong [Cơ chế Hydration & Marker SSR](hydration) hoặc chi tiết điều hướng trong [Bộ định tuyến](router).
