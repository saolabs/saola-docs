---
title: Tệp .sao
description: Cấu trúc một tệp .sao: phần khai báo, template markup, layout, block và script TypeScript.
---

# Tệp .sao

Mỗi tệp `.sao` mô tả một màn hình hoặc thành phần giao diện duy nhất, được biên dịch đồng thời cho server SSR, trình duyệt và ứng dụng native.

## Cấu trúc tổng thể của một tệp `.sao`

```sao
@use saolaui::{ Theme, Button }
@use __component__ + 'todo-item' as TodoItem

@prop initialItems: Todo[] = []

@state items: Todo[] = initialItems
@state draft: string = ''
@computed remaining: number = items.filter((t) => !t.done).length

@await

<script setup lang="ts">
function add(): void {
    const title = draft.trim()
    if (!title) return
    setItems([...items, { id: Date.now(), title, done: false }])
    setDraft('')
}
</script>

<template>
    @extends(__layout__ + 'site', { title: 'Việc cần làm' })
    @block('content')
        <section class="todos">
            <form @submit.prevent(add())>
                <input @bind(draft) placeholder="Việc mới">
                <Button variant="filled" label="Thêm" />
            </form>
            <p>Còn {{ remaining }} việc</p>
            <ul>
                <TodoItem #foreach="items as item" #key="item.id" :item="item" />
            </ul>
        </section>
    @endblock
</template>
```

## Quy tắc tổ chức tệp

1. **Mọi khai báo đặt ở đầu file**, bên ngoài `<script>` và `<template>`: `@use`, `@import`, `@props`, `@state`, `@computed`, `@const`, `@let`, `@asset`, rồi `@await`, `@useAuth`.
2. **`<script setup>` chỉ chứa hàm và lifecycle**, không viết `import` hay khai báo biến ở đây. Nếu view không cần hàm riêng thì bỏ hẳn khối `<script setup>`.
3. **`<template>` chứa phần markup** dùng chung cho mọi nền tảng.
4. **Không viết `@viewtype`**: compiler tự suy ra vai trò của view (layout nếu được `@extends`, page nếu handler gọi thẳng, component nếu được view khác gọi).

## Layout, block và thẻ meta SEO

Trang kế thừa layout bằng `@extends` và điền nội dung vào các `@block`:

- `@extends(__layout__ + 'site', { seo: seo, tab: 'home' })`
- `@block('content') ... @endblock` (gắn vào layout qua `@useBlock('content')`)
- `@section('meta:title', 'Tiêu đề')`, `@section('meta:description', '...')`, `@section('meta:canonical', seo.canonical)`

Layout gốc (`layouts/*`) và trang độc lập (`modules/*` không có `@extends`) tự động được bọc vào `resources/views/_system/app.html` khi biên dịch SSR — không cần tự viết chỉ thị nào.

### Bước tiếp theo

Xem đầy đủ cú pháp khai báo trong [Khai báo](declarations).
