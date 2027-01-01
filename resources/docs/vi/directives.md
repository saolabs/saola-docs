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

### Nhiều giá trị (`@switch`)

```sao
@switch(status)
    @case('open')
        <p>Đang mở</p>
        @break
    @default
        <p>Đã đóng</p>
@endswitch
```

Nếu quen Blade: không có `@isset`, `@unless` và `@forelse`, hãy viết bằng `@if`.

## Vòng lặp (`#foreach` và `@foreach`)

Luôn gắn `#key` ổn định cho phần tử trong vòng lặp để hydrate trình duyệt và đối chiếu giao diện SwiftUI/Compose hoạt động chính xác:

```sao
<ul>
    <li #foreach="items as item" #key="item.id">
        {{ item.name }}
    </li>
</ul>
```

Dùng id hoặc slug làm khoá. Khoá có dấu cách, như tiêu đề, làm danh sách trống khi trình duyệt tiếp quản trang do server render.

Có thể dùng `@foreach(items as item) ... @endforeach` khi cần lặp qua nhiều thẻ anh em liên tiếp.

`foreach` không cho số thứ tự. Muốn đánh số dòng thì đếm bằng `@for`:

```sao
<ol>
    @for(i = 0; i < items.length; i++)
        <li>{{ i + 1 }}. {{ items[i].name }}</li>
    @endfor
</ol>
```

## Ràng buộc thuộc tính và nội dung

| Cú pháp | Ý nghĩa | Ví dụ |
|---|---|---|
| `:attr="expr"` | Truyền prop hoặc thuộc tính động; giá trị `false` thì bỏ thuộc tính đó | `:label="seo.language"` |
| `@bind(state)` | Ràng buộc nhập liệu hai chiều | `<input @bind(title)>` |
| `@class({ ... })` | Bật/tắt class CSS theo điều kiện | `@class({ 'nav-link': true, 'nav-on': active })` |
| `@disabled(cond)` | Vô hiệu hóa nút theo điều kiện | `<button @disabled(busy)>Lưu</button>` |
| `@checked(cond)` | Đánh dấu chọn theo điều kiện | `<input type="checkbox" @checked(done) @change(setDone(!done))>` |
| `{{ expr }}` | In văn bản đã escape an toàn | `<h1>{{ page.title }}</h1>` |
| `{!! html !!}` | In nguyên HTML, chỉ dùng cho nội dung bạn tin cậy. SwiftUI và Compose hiện thẻ ra thành chữ | `<div>{!! page.body !!}</div>` |

> **Lưu ý cho native**: Không ghép tên class bằng chuỗi kiểu `class="tab-{{ name }}"` nếu CSS cần khớp selector. Hãy dùng `@class({ 'tab-a': name === 'a' })`.

## Bắt sự kiện

```sao
<form @submit.prevent(save())>
    <input value="{{ name }}" @input(setName(event.target.value))>
    <button type="button" @click(reset())>Đặt lại</button>
</form>
```

Các sự kiện hỗ trợ xuyên suốt web và native gồm `@click`, `@submit.prevent`, `@input`, `@change`.

Trên thẻ thường, `event` là sự kiện của trình duyệt nên chữ vừa gõ là `event.target.value`. Component [saola-ui](saola-ui) đưa thẳng giá trị qua `$event`.

### `<select>`

Viết cả hai chiều:

```sao
<select value="{{ color }}" @change(setColor(event.target.value))>
    <option value="red" :selected="color === 'red'">Đỏ</option>
    <option value="blue" :selected="color === 'blue'">Xanh</option>
</select>
```

Web đọc `selected` trên từng mục; iOS và macOS đọc `value` trên `<select>`. Tới `saola-compiler` 0.0.28, `@bind` trên `<select>` hiện danh sách trống ở iOS và macOS.

## Phần dành cho một nền tảng

`@only('ios', 'android') … @endonly` và `<ios> … </ios>` giữ một phần template cho đúng những nền tảng được nêu tên. Xem [Native Bridges](native-bridges).

## Slot đặt tên (`#slot`)

Truyền nội dung vào từng vùng có tên của component thư viện:

```sao
<Scaffold>
    <header #slot="header">...</header>
    <NavBar #slot="bottomBar">...</NavBar>
    <main>Nội dung chính mặc định</main>
</Scaffold>
```
