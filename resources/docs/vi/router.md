---
title: Router & Điều hướng
description: Route có tên, phân giải href(), chế độ History vs Hash, navigation guard và cơ chế điều hướng đồng nhất giữa @saolabs/client và SaolaNative.
---

# Router & Điều hướng

Router của Saola vận hành thống nhất từ History API trên Web, chế độ Hash trong gói tĩnh (`saola dist` / Tauri) đến stack màn hình của SwiftUI và Jetpack Compose (`SaolaRouter`). Xem thêm [Luật URL, tên route & origin](url-and-routes) để nắm quy tắc không viết cứng URL trong view `.sao`.

## Route có tên & tham số trong template

Dùng `href(routeName, params)` trong HTML và thuộc tính `to` / `:params` trên thành phần điều hướng của `saola-ui`:

```sao
<a href="{{ href('web.docs.show', { slug: 'installation' }) }}">Cài đặt</a>
<a href="{{ href(__site.rp + 'docs.show', { slug: item.slug }) }}">{{ item.title }}</a>

<NavItem icon="book" label="Tài liệu" to="web.docs.show" :params="{ slug: 'introduction' }" />
```

### Segment động & segment tùy chọn

Pattern hỗ trợ chuẩn `{param}` bắt buộc và `{param?}` tùy chọn:

- Tham số bắt buộc (`/users/{id}`) được thay thế và percent-encode tự động.
- Tham số tùy chọn (`/docs/{section?}/{slug}`) tự rút gọn sạch dấu `/` khi không truyền giá trị.
- Query string và `#fragment` được giữ nguyên vẹn cả trên Web lẫn `SaolaRouter.match`.

## Điều hướng bằng mã (`App.Router`)

Bên trong `<script setup>` hoặc module TypeScript dùng chung, gọi qua `App.Router` (sắp có [tên ngắn hơn](url-and-routes)):

```ts
function openUser(id: number): void {
    App.Router.go('web.users.show', { id })
}

function replaceTab(tab: string): void {
    App.Router.replace(App.Router.href('web.users.show', { id: userId, tab }))
}

function shareUrl(slug: string): string {
    return App.Router.href('web.docs.show', { slug })
}
```

| Phương thức | Web (SSR / SPA) | Bản Dist (`hash`) | Native (SwiftUI / Compose) |
|---|---|---|---|
| `App.Router.href(name, params)` | Path tương đối hoặc origin khác context | Hash an toàn hoặc full origin (`apiUrl`) | Path khớp route hoặc full URL |
| `App.Router.go(name, params)` | `history.pushState` + tải JSON envelope | Đổi hash + tải JSON | Đẩy màn hình vào stack native |
| `App.Router.navigate(target)` | Như `go`, nhận đường dẫn hoặc tên route không tham số | Như bên | Như bên |
| `App.Router.replace(target)` | `history.replaceState` | Thay thế entry hash | Thay màn hình trên đỉnh stack |
| `App.Router.back()` | `history.back()` | Lùi hash history | Pop màn hình khỏi stack native |
| `App.Router.current()` | `{ name, path, params, query }` của màn đang mở, hoặc `null` | Như bên | Như bên |

> `navigate()` và `replace()` nhận **tên route** (`'web.todos'`) hoặc **đường dẫn** (`/users/42?tab=posts#bio`). Cần truyền tham số thì đưa cho chúng kết quả của `href()`.

Trong app đóng gói, `go()` tới trang của context khác sẽ rời khỏi app: `href()` trả về địa chỉ đầy đủ trên website và địa chỉ đó mở bằng trình duyệt của người dùng.

> Tới `@saolabs/client` 1.21.0, phần kiểu chưa khai `current()`, `back()` và `addNavigationGuard()`, nên `saola check` sẽ báo lỗi. Với các bản đó, khai chúng một lần trong một tệp `.d.ts` của dự án:
>
> ```ts
> export {}
> declare module '@saolabs/client' {
>     interface RouterInterface {
>         current(): { name: string; path: string; params: Record<string, any>; query: Record<string, any> } | null
>         back(): void
>         addNavigationGuard(guard: (to: any, from: any) => boolean): () => void
>     }
> }
> ```

## Guard bảo vệ điều hướng (`beforeEach` & `addNavigationGuard`)

Dùng `beforeEach` / `afterEach` cho hook toàn cục của host, hoặc dùng `addNavigationGuard` trong form/màn hình để gắn thêm guard mà không đè lên guard của hệ thống:

```ts
let disposeGuard: (() => void) | null = null

function mounted(): void {
    disposeGuard = App.Router.addNavigationGuard((to, from) => {
        if (dirty) {
            return window.confirm('Rời trang khi chưa lưu thay đổi?')
        }
        return true
    })
}

function unmounted(): void {
    disposeGuard?.()
}
```

Trả về `false` sẽ hủy chuyển trang trước khi unmount màn hình và tự động khôi phục URL cũ (hoạt động cho cả History, Hash và nút Back của trình duyệt).

## Liên kết ngoài & tải lại toàn trang

Gắn `data-nav="false"` cho liên kết cần tải lại toàn trang (tải file, mở trang ngoài):

```sao
<a data-nav="false" href="https://github.com/saolabs" rel="noopener">GitHub</a>
```

Trên app native SwiftUI/Compose, và trong app Tauri có `saola-tauri` 0.2, liên kết `https://` ra ngoài hoặc tới context khác mở bằng trình duyệt của người dùng.
