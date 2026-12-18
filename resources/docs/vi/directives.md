---
title: Directive
description: Rẽ nhánh điều kiện, vòng lặp, ràng buộc hai chiều, class động, sự kiện và slot trong template .sao.
---

# Directive

Template `.sao` hỗ trợ cả directive dạng thuộc tính (`#if`, `#foreach`, `@bind`, `@click`) và dạng khối (`@if ... @endif`, `@foreach ... @endforeach`), biên dịch đồng bộ sang MiniJinja, DOM trình duyệt và SwiftUI/Compose.

## Render có điều kiện

### Dạng thuộc tính (`#if`, `#elseif`, `#else`)

```sao
<p #if="error" class="alert">{{ error }}</p>
<p #elseif="loading" class="muted">Đang tải...</p>
<p #else>Sẵn sàng</p>
```

### Dạng khối (`@if`, `@elseif`, `@else`, `@endif`)

```sao
@if(drawer)
    <IconButton icon="menu" :label="trans('web.docs.contents')" @click(setDrawerOpen(true)) />
@else
    <a class="brand" href="{{ href(__site.rp + 'home') }}">Saola</a>
@endif
```

## Vòng lặp (`#foreach` và `@foreach`)

Luôn gắn `#key` ổn định cho phần tử trong vòng lặp để hydrate trình duyệt và đối chiếu giao diện SwiftUI/Compose hoạt động chính xác:

```sao
<ul>
    <li #foreach="items as item" #key="item.id">
        {{ item.name }}
    </li>
</ul>
```

Có thể dùng `@foreach(items as item) ... @endforeach` khi cần lặp qua nhiều thẻ anh em liên tiếp.

## Ràng buộc thuộc tính và nội dung

| Cú pháp | Ý nghĩa | Ví dụ |
|---|---|---|
| `:attr="expr"` | Truyền prop hoặc thuộc tính động | `:label="seo.language"` |
| `@bind(state)` | Ràng buộc nhập liệu hai chiều | `<input @bind(title)>` |
| `@class({ ... })` | Bật/tắt class CSS theo điều kiện | `@class({ 'nav-link': true, 'nav-on': active })` |
| `@disabled(cond)` | Vô hiệu hóa nút theo điều kiện | `<button @disabled(busy)>Lưu</button>` |
| `{{ expr }}` | In văn bản đã escape an toàn | `<h1>{{ page.title }}</h1>` |

> **Lưu ý cho native**: Không ghép tên class bằng chuỗi kiểu `class="tab-{{ name }}"` nếu CSS cần khớp selector. Hãy dùng `@class({ 'tab-a': name === 'a' })`.

## Bắt sự kiện

```sao
<form @submit.prevent(save())>
    <input value="{{ name }}" @input(setName(value(event)))>
    <button type="button" @click(reset())>Đặt lại</button>
</form>
```

Các sự kiện hỗ trợ xuyên suốt web và native gồm `@click`, `@submit.prevent`, `@input`, `@change`.

## Slot đặt tên (`#slot`)

Truyền nội dung vào từng vùng của layout hoặc component thư viện:

```sao
<Scaffold>
    <header #slot="header">...</header>
    <NavBar #slot="bottomBar">...</NavBar>
    <main>Nội dung chính mặc định</main>
</Scaffold>
```

### Bước tiếp theo

Tìm hiểu cách tách và tái sử dụng giao diện trong [Components](components).
