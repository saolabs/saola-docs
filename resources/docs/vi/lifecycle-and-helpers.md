---
title: Vòng đời & Helper
description: Hook vòng đời script (mounted, unmounted), các hàm helper trong template (trans, href, count, value) và quy tắc script.
---

# Vòng đời & Helper

Saola cung cấp tập hook vòng đời gọn nhẹ cho `<script setup>` cùng các hàm helper dựng sẵn trong template, biên dịch đồng nhất giữa MiniJinja, JavaScript trình duyệt, SwiftUI và Jetpack Compose.

## Hook vòng đời trong `<script setup>`

Khai báo hàm tên `mounted` và `unmounted` bên trong `<script setup lang="ts">` cho các tác vụ chỉ chạy sau khi màn hình đã gắn vào client:

```sao
@state seconds: number = 0

<script setup lang="ts">
let timer: number | undefined

function mounted(): void {
    timer = setInterval(() => setSeconds((now) => now + 1), 1000)
}

function unmounted(): void {
    if (timer !== undefined) clearInterval(timer)
}
</script>

<template>
    <p>Đã trôi qua: {{ seconds }}s</p>
</template>
```

> **An toàn khi SSR**: Hook vòng đời và các hàm trong `<script setup>` không bao giờ chạy trong lúc render MiniJinja trên server. Phần markup render lần đầu chỉ nên phụ thuộc vào `@props`, giá trị khởi tạo của `@state` và `@computed`.

## Các hàm helper dựng sẵn trong template

| Helper | Nơi chạy | Chức năng |
|---|---|---|
| `trans(key)`, `text(key)` | SSR, Web, Native | Tra chuỗi dịch từ `lang/<locale>/<context>.json` |
| `href(name, params?)` | SSR, Web, Native | Giải tên route thành URL hoặc đường dẫn tương đối |
| `count(arr)` | SSR, Web, Native | Lấy độ dài mảng an toàn (`count(page.toc) > 0`) |
| `value(event)` | Web, Native | Lấy giá trị chuỗi từ sự kiện `@input` hoặc `@change` |
| `checked(event)` | Web, Native | Lấy trạng thái boolean từ checkbox hoặc switch |

## Biến ngữ cảnh toàn cục

| Biến | Nội dung |
|---|---|
| `__site` | Cấu hình site đang dùng (`locale`, tiền tố route `rp`, `url`) do `SaolaPage::site()` truyền xuống |
| `__layout__` | Tiền tố thư mục layout (`layouts.`) cho `@extends(__layout__ + 'site')` |
| `__component__` | Tiền tố thư mục component (`components.`) cho `@use __component__ + 'card' as Card` |
| `__module__` | Tiền tố module hiện tại dùng khi gọi view con cùng thư mục |

## Từng bước: xử lý form nhập liệu an toàn cho cả Web & Native

1. Khai báo state ở đầu tệp:
   ```sao
   @state email: string = ''
   @state agreed: boolean = false
   ```
2. Ràng buộc ô nhập qua `@bind(...)` hoặc `value(event)` / `checked(event)`:
   ```sao
   <input type="email" value="{{ email }}" @input(setEmail(value(event)))>
   <input type="checkbox" :checked="agreed" @change(setAgreed(checked(event)))>
   ```
3. Tuyệt đối không đọc giá trị qua `document.getElementById(...)`: SwiftUI và Jetpack Compose không có DOM. Hãy đọc từ `@state`. Với form dài, `new FormData(event.currentTarget)` trong hàm xử lý `@submit` chạy được trên web, iOS, macOS và Android khi dùng `saola-compiler` từ 0.0.18 và `saola-native` từ 0.4.8.
