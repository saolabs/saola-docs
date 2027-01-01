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

`<script setup>` gọi thẳng `href` và `go`; tệp `.ts` thì import chúng từ `@saolabs/client` trước. Các hàm còn lại nằm ở `App.Router`:

```ts
function openUser(id: string): void {
    go('web.users.show', { id })
}

function replaceTab(tab: string): void {
    App.Router.replace(href('web.users.show', { id: userId, tab }))
}

function shareUrl(slug: string): string {
    return href('web.docs.show', { slug })
}
```

| Phương thức | Web (SSR / SPA) | Bản Dist (`hash`) | Native (SwiftUI / Compose) |
|---|---|---|---|
| `href(name, params)` | Path tương đối hoặc origin khác context | Hash an toàn hoặc full origin (`apiUrl`) | Path khớp route hoặc full URL |
| `go(name, params)` | `history.pushState` + tải JSON envelope | Đổi hash + tải JSON | Đẩy màn hình vào stack native |
| `App.Router.navigate(target)` | Như `go`, nhận đường dẫn hoặc tên route không tham số | Như bên | Như bên |
| `App.Router.replace(target)` | `history.replaceState` | Thay thế entry hash | Thay màn hình trên đỉnh stack |
| `App.Router.back()` | `history.back()` | Lùi hash history | Pop màn hình khỏi stack native |
| `App.Router.current()` | `{ name, path, params, query }` của màn đang mở, hoặc `null` | Như bên | Như bên |

> `navigate()` và `replace()` nhận **tên route** (`'web.todos'`) hoặc **đường dẫn** (`/users/42?tab=posts#bio`). Cần truyền tham số thì đưa cho chúng kết quả của `href()`.

Trong app đóng gói, `go()` tới trang của context khác sẽ rời khỏi app: `href()` trả về địa chỉ đầy đủ trên website và địa chỉ đó mở bằng trình duyệt của người dùng.

> Tới `@saolabs/client` 1.22.0, phần kiểu chưa khai `current()`, `back()` và `addNavigationGuard()`, nên `saola check` sẽ báo lỗi. Với các bản đó, khai chúng một lần trong một tệp `.d.ts` của dự án:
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

`App.Router.beforeEach` và `afterEach` theo dõi mọi lần chuyển trang của cả site. Với một màn hình, dùng `addNavigationGuard`: nó gắn thêm một guard cạnh các guard khác và trả về hàm gỡ guard đó.

```sao
@state dirty: boolean = false
@cache(false)

<script web setup lang="ts">
let removeGuard: (() => void) | null = null

function mounted(): void {
    removeGuard = App.Router.addNavigationGuard(() => {
        return !dirty || window.confirm('Rời trang khi chưa lưu thay đổi?')
    })
}

function unmounted(): void {
    removeGuard?.()
}
</script>
```

`@cache(false)` bỏ trang ngay khi người đọc rời đi, nên guard cũng đi theo. Thiếu nó thì trang vẫn nằm trong bộ nhớ và tiếp tục hỏi.

Guard chỉ có trong web client, vì vậy script ghi `web`. Nếu app desktop dùng Tauri, viết `<script setup="web,macos,windows,linux">`. Trên iOS và Android, hãy lưu bản nháp thay cho việc hỏi.

Trả về `false` sẽ hủy chuyển trang trước khi unmount màn hình và tự động khôi phục URL cũ (hoạt động cho cả History, Hash và nút Back của trình duyệt).

## Liên kết ngoài & tải lại toàn trang

Gắn `data-nav="false"` cho liên kết cần tải lại toàn trang (tải file, mở trang ngoài):

```sao
<a data-nav="false" href="https://github.com/saolabs" rel="noopener">GitHub</a>
```

Trên app native SwiftUI/Compose, và trong app Tauri có `saola-tauri` 0.2, liên kết `https://` ra ngoài hoặc tới context khác mở bằng trình duyệt của người dùng.
