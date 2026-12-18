---
title: Cơ chế Hydration & Marker SSR
description: Cách HTML render sẵn từ server (MiniJinja) bàn giao mượt mà cho @saolabs/client qua marker comment và chuỗi layout.
---

# Cơ chế Hydration & Marker SSR

Saola tránh render thừa hai lần khi mở trang: server Rust render sẵn HTML hoàn chỉnh kèm marker comment và ID định danh, còn `@saolabs/client` **nhận lại đúng các nút DOM đó** tại chỗ rồi mới chuyển sang chế độ SPA (CSR).

## 1. Hợp đồng marker comment

Template phía server và mã JS phía client dùng chung một định dạng marker duy nhất từ `MarkerRegistry`:

```html
<!--s:{type}:{id}-s--> ...DOM nodes... <!--s:{type}:{id}-e-->
```

- `s` là tiền tố Saola.
- `{id}` có dạng `{viewId}-{hash}` (riêng `view` dùng thẳng `{viewId}`).
- Compiler sinh cùng một mã hash ổn định cho cùng node trên cả server lẫn client.

| Loại (`type`) | Viết tắt | Thành phần / Vai trò |
|---|---|---|
| `view` | `v` | Vùng ranh giới ngoài cùng của view |
| `reactive` | `r` | Khối điều kiện/vòng lặp phản ứng (`@if`, `@foreach`, `@switch`) |
| `output` | `o` | Biểu thức nội suy văn bản hoặc HTML (`{{ ... }}`) |
| `block` | `b` | Nội dung `@block('name')` từ view con |
| `blockoutlet` | `bo` | Khe cắm `@useBlock('name')` trong layout |
| `fragment` | `frg` | Nhóm fragment |
| `component` | `c` | Ranh giới component con (`<MyCard />`) |
| `yield` | `y` | Điểm chèn yield |
| `foreach` / `forelse` / `each` | `fe` / `fls` / `ea` | Marker các vòng lặp |

## 2. Cách từng phần tử nhận lại DOM SSR

Khi `ViewManager` chạy ở chế độ `initMode: 'hydrate'`, constructor của từng phần tử tìm và gắn với DOM có sẵn thay vì gọi `document.createElement`:

| Loại phần tử | Cách nhận DOM sẵn có |
|---|---|
| `Html` element | Tìm theo class `{viewId}-{hash}` trong `parentElement.element` (thiếu mới tạo bổ sung) |
| `Output` | Quét cặp comment `s:o:{id}-s` / `-e` trong phần tử cha và nhận text node ở giữa |
| `Reactive` | Quét cặp `s:r:{id}-s` / `-e`; `_hydrateChildren()` chạy factory con ở chế độ hydrate mà không chèn lại node |
| `Wrapper` | Quét cặp comment `s:v:{viewId}-s` / `-e` |
| `BlockOutlet` | Quét cặp `s:bo:{id}-s` / `-e` bằng một `TreeWalker` độc lập |

> Trong pha hydrate, `render()` dựng cây đối tượng JS và gắn event listener mà **không** gọi `appendChild` hay `insertBefore`. Xong pha này, `initMode` chuyển về `'create'` để mọi cập nhật state về sau chạy theo cơ chế CSR bình thường.

## 3. Thứ tự 5 bước của vòng đời hydrate

Vì nhánh `@if` và `#foreach` phụ thuộc vào giá trị state, state **phải** được nạp khớp với server trước khi chạy render hydrate:

```text
1. commitData()                             // Khôi phục props/state khớp HTML server
2. states.__.flushNow()                     // Bỏ qua lượt flush thừa trước khi subscribe
3. mainElement.render() + hydrateElementList() // Nhận marker DOM & gắn listener tại chỗ
4. ctrl.initMode = 'create'                 // Từ đây các thay đổi dùng CSR
5. start() → flushReactiveUpdatesNow() → active()
```

## 4. Hydrate chuỗi layout (`@extends` + `@block`)

Khi trang con kế thừa layout (`@extends(__layout__ + 'site')`), server render khung layout chứa các `BlockOutlet` (`s:bo:...`) và lấp nội dung từ `@block` của trang:

1. `ViewManager.discoverChainViewId(mountRoot, excludeIds)` dò `viewId` của layout từ comment `<!--s:v:{id}-s-->` trong container trước khi render layout.
2. Nạp `commitData()` cho cả layout và trang con.
3. Layout nhận khung HTML ngoài và các `BlockOutlet`.
4. `BlockManager.mountAllHydrate()` khớp block theo tên và chạy hydrate nội dung con ngay bên trong cặp marker của `BlockOutlet` (không xóa DOM).
5. `start()` chạy kích hoạt cho layout, các block và trang con.

## 5. Thẻ metadata khởi động SSR (`data-ref="saola-ssr"`)

Cuối trang HTML SSR, shell hệ thống (`resources/views/_system/app.html` qua `saola_ssr_boot_json`) nhúng một thẻ JSON nhỏ:

```html
<div id="app-root" data-server-rendered="true"><!-- ...HTML SSR... --></div>
<script type="application/json" data-ref="saola-ssr">
  {"container":"#app-root","view":"web.modules.home.index","viewId":"r8d25082d"}
</script>
```

Client đọc thẻ này khi tải trang, hydrate `#app-root` sạch sẽ, và từ đó tiếp quản mọi click liên kết nội bộ bằng điều hướng SPA tức thì.

### Bước tiếp theo

Xem thêm cách Router tiếp quản chuyển trang ở [Bộ định tuyến](router) hoặc cấu hình SSR ở phía server tại [SSR & Hydration (Backend)](ssr).
