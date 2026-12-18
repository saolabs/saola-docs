---
title: Khai báo
description: Các khai báo đầu tệp (@import, @use, @props, @state, @computed, @const, @let, @asset) và chỉ thị cấp view.
---

# Khai báo

Toàn bộ khai báo của một view `.sao` nằm ở **đầu file, ngoài `<script>` và `<template>`**. Cách viết tập trung này giúp MiniJinja (SSR), TypeScript/JavaScript và bộ sinh mã SwiftUI/Compose đọc cùng một cấu trúc dữ liệu.

## Thứ tự các nhóm khai báo

Đặt các nhóm theo thứ tự sau, cách nhau bởi một dòng trống:

1. **Chỉ thị cấp view** (trên cùng): `@await`, `@cache(...)`
2. **Nạp module & view con**: `@import`, `@use`
3. **Dữ liệu đầu vào**: `@props`
4. **Trạng thái phản ứng**: `@state`, `@computed`
5. **Hằng và tài nguyên**: `@const`, `@let`, `@asset`

## Nạp JS/TS và view con

| Chỉ thị | Mục đích | Ví dụ |
|---|---|---|
| `@use(đường_dẫn as Tên)` | Nạp view con thành thẻ `<Tên />` | `@use(__component__ + 'nav' as DocsNav)` |
| `@use saolaui::{ ... }` | Nạp thành phần từ thư viện UI | `@use saolaui::{ Theme, Scaffold, Button }` |
| `@import( ... from '...' )` | Nhập hàm hoặc kiểu TypeScript | `@import({ money } from '@web/lib/format')` |

Dùng `@import(type { Row } from './types')` khi chỉ cần kiểu TypeScript; bản dịch Jinja/SSR tự động bỏ qua import JS.

## `@props` (dữ liệu vào chỉ đọc)

Dùng `@props` cho mọi dữ liệu truyền từ `SaolaPage` ở Rust hoặc từ view cha vào component. Luôn khai báo kiểu và giá trị mặc định rõ ràng để giao diện native hiển thị ngay trước khi dữ liệu mạng tải xong:

```sao
@props {
    title: string = '',
    items: Item[] = [],
    active: boolean = false
}
```

Dạng một prop (`@prop`, có thể bỏ ngoặc):

```sao
@prop title: string = 'Saola'
```

## `@state` và `@computed`

`@state` tạo trạng thái phản ứng kèm hàm cập nhật `set<Tên>`:

```sao
@state open: boolean = false
@state query: string = ''
@computed filteredCount: number = items.filter((i) => i.name.includes(query)).length
```

- Cập nhật state bằng `setOpen(!open)` hoặc `setQuery(value(event))`.
- Trong `<script setup>`, đọc trực tiếp tên biến `@computed` sẽ tự gọi getter hiện tại.

## `@const`, `@let` và `@asset`

```sao
@const PAGE_SIZE: number = 20
@asset logo = 'images/logo.png'
```

## Chỉ thị cấp view (`@await`, `@cache`)

Đặt `@await` ở dòng đầu tiên của trang cần chờ dữ liệu từ handler Rust hoặc nạp `SaolaPageData` trên app native.

### Bước tiếp theo

Xem các chỉ thị điều khiển trong template tại [Directive](directives).
