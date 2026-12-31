---
title: Tệp .sao
description: Hướng dẫn đầy đủ cấu trúc một tệp .sao: thứ tự khai báo, cú pháp rút gọn, state/computed, script setup TypeScript, template, layout/block và quy tắc đa nền tảng.
---

# Tệp .sao

Mỗi tệp `.sao` mô tả một màn hình (`modules/*`), layout (`layouts/*`) hoặc thành phần giao diện (`components/*`). Trình biên dịch `rust-saoc` đọc một tệp `.sao` duy nhất và sinh ra đồng thời:
- Template **MiniJinja** cho SSR trên server Rust.
- Module **TypeScript/JS** cho hydrate và điều hướng SPA trên trình duyệt (`@saolabs/client`).
- View **SwiftUI** (iOS/macOS), **Jetpack Compose** (Android) và **Rust desktop** (khi dùng cấu hình native).

## Cấu trúc chuẩn của một tệp `.sao`

```sao
@use saolaui::{ Theme, Surface, TextField, Button }
@use __component__ + 'todo-item' as TodoItem

@import { formatDate } from '../utils/date'

@props {
    initialItems: Todo[] = [],
    filter: string = 'all'
}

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

function toggle(id: number): void {
    setItems(items.map((t) => (t.id === id ? { ...t, done: !t.done } : t)))
}
</script>

<template>
    @extends(__layout__ + 'site', { seo: seo, tab: 'todos' })
    @section('meta:title', 'Việc cần làm — ' + trans('web.name'))
    @section('meta:description', 'Quản lý danh sách công việc đồng bộ đa nền tảng')
    @block('content')
        <Surface padding="md" shape="lg" :border="true">
            <form @submit.prevent(add())>
                <TextField placeholder="Việc mới" :value="draft" @input(setDraft($event)) />
                <Button variant="filled" @click(add())>Thêm</Button>
            </form>
            <p>Còn {{ remaining }} việc chưa xong</p>
            <ul>
                <TodoItem #foreach="items as item" #key="item.id" :item="item" @toggle(toggle(item.id)) />
            </ul>
        </Surface>
    @endblock
</template>
```

## Thứ tự khai báo ở đầu tệp

Mọi khai báo nằm **bên ngoài** `<script setup>` và `<template>`, theo đúng thứ tự:

1. **Nạp view con**: `@use saolaui::{ ... }` hoặc `@use __component__ + 'card' as Card` (hỗ trợ cả dạng có ngoặc `@use('...' as Name)` hoặc bỏ ngoặc).
2. **Import JS/TS**: `@import { fn } from '../app/helpers'` (không viết `import ...` bên trong `<script setup>`).
3. **Dữ liệu đầu vào (`@props`)**: Khai báo bằng `@props { name: string = 'x' }` hoặc từng dòng `@prop title: string = ''`. Compiler tự nhận biết prop từ route/SSR hoặc component cha truyền vào. *(View cũ dùng `@vars` vẫn chạy, nhưng nên chuyển dần sang `@props`.)*
4. **State & Computed**: `@state count: number = 0` tự sinh hàm cập nhật `setCount(next)` (hoặc `setCount((prev) => prev + 1)`). `@computed total: number = count * 2` tự tính lại khi phụ thuộc đổi.
5. **Hằng & tài nguyên**: `@const`, `@let`, `@asset`.
6. **Chỉ thị cấp view**: `@await` (trang đợi dữ liệu từ handler Rust khi điều hướng SPA), `@useAuth` (gắn thông tin người dùng hiện tại), `@cache`.

## Quy tắc `<script setup lang="ts">` (SaolaScript)

- Chỉ chứa **hàm** và **hook vòng đời** (`mounted()`, `unmounted()`, `updated()`).
- Nên khai báo kiểu rõ ràng cho tham số và giá trị trả về, tránh `any`.
- **Không đụng DOM hay biến toàn cục trình duyệt** (`window`, `document`, `localStorage`, `fetch`) trong mã dùng chung `.sao`, vì tệp này còn biên dịch sang SwiftUI/Compose. Hãy dùng:
  - `@state` / `@bind` cho giao diện.
  - `App.Http`, `App.Router`, `App.Storage`, `App.Store`, `App.Auth`, `App.Helper`, `App.Native`.
  - Mã chỉ chạy trên trình duyệt thì đặt trong `<script web setup>` hoặc tệp `*.web.ts`, rồi kiểm tra bằng `saola check`. Phần riêng cho nền tảng khác xem [Native Bridges](native-bridges).

## Layout, Block và SEO Meta

- **Kế thừa layout**: `@extends(__layout__ + 'site', { seo: seo, tab: 'home' })` (có thể bỏ ngoặc).
- **Điền nội dung**: `@block('content') ... @endblock` khớp với `@useBlock('content')` trong layout.
- **Thẻ `<head>` SEO**: `@section('meta:title', ...)`, `@section('meta:description', ...)`, `@section('meta:canonical', seo.canonical)`.
- **Tự suy vai trò view**: Không viết `@viewtype`. Compiler tự suy ra **layout** (nếu được `@extends`), **page** (nếu route gọi trực tiếp), hoặc **component** (nếu được view khác `@use`).
- Layout gốc (`layouts/*`) và page không có `@extends` tự động lồng vào `resources/views/_system/app.html` khi SSR.

## Kiểm tra lỗi trước khi build

```bash
saola check
```

Một lệnh này tìm chỗ đụng DOM và lỗi cú pháp trong mọi view, rồi kiểm kiểu phần mã dùng chung. Muốn kiểm riêng một phần thì ghi tên tệp hoặc thư mục:

```bash
saola check resources/saola/web/views/modules/todos
```
