---
title: Vòng đời & Helper
description: Hook vòng đời script (mounted, unmounted), các hàm helper trong template (trans, href, count) và quy tắc script.
---

# Vòng đời & Helper

Saola cung cấp tập hook vòng đời gọn nhẹ cho `<script setup>` cùng các hàm helper dựng sẵn trong template, biên dịch đồng nhất giữa MiniJinja, JavaScript trình duyệt, SwiftUI và Jetpack Compose.

## Hook vòng đời trong `<script setup>`

Khai báo hàm tên `mounted` và `unmounted` bên trong `<script setup lang="ts">` cho các tác vụ chỉ chạy sau khi màn hình đã gắn vào client:

```sao
@state seconds: number = 0
@state running: boolean = false

<script setup lang="ts">
async function mounted(): Promise<void> {
    setRunning(true)
    while (running) {
        await App.Native.sleep(1000)
        if (running) setSeconds(seconds + 1)
    }
}

function unmounted(): void {
    setRunning(false)
}
</script>

<template>
    <p>Đã trôi qua: {{ seconds }}s</p>
</template>
```

> **An toàn khi SSR**: Hook vòng đời và các hàm trong `<script setup>` không bao giờ chạy trong lúc render MiniJinja trên server. Phần markup render lần đầu chỉ nên phụ thuộc vào `@props`, giá trị khởi tạo của `@state` và `@computed`.

`App.Native.sleep(ms)` chờ được trên mọi nền tảng. `setInterval` là của trình duyệt nên `saola check` không cho dùng trong mã dùng chung.

### Rời trang rồi quay lại (web)

Client web giữ lại những trang người đọc vừa rời (tối đa mười trang, trong mười phút) để quay lại là thấy ngay. Vì vậy trên web một trang chạy nhiều hook hơn trên điện thoại:

| Hook | Chạy khi | Nơi chạy |
|---|---|---|
| `mounted()` | Màn hình hiện ra lần đầu | Web, iOS, macOS, Android |
| `paused()`, `resumed()` | Người đọc rời trang, rồi quay lại | Chỉ web |
| `unmounted()` | Màn hình mất hẳn. Trên web là lúc trang đang giữ bị bỏ đi | Web, iOS, macOS, Android |

Việc phải dừng ngay khi người đọc rời trang, như đồng hồ hay video, thì dừng cả trong `paused()`. Đặt `@cache(false)` ở đầu tệp nếu muốn client bỏ trang ngay lúc rời đi.

## Các hàm helper dựng sẵn trong template

| Helper | Nơi chạy | Chức năng |
|---|---|---|
| `trans(key)`, `text(key)` | SSR, Web, Native | Tra chuỗi dịch từ `lang/<locale>/<context>.json` |
| `href(name, params?)` | SSR, Web, Native | Giải tên route thành URL hoặc đường dẫn tương đối |
| `count(arr)` | SSR, Web, Native | Lấy độ dài mảng an toàn (`count(page.toc) > 0`) |

## Biến ngữ cảnh toàn cục

| Biến | Nội dung |
|---|---|
| `__site` | Cấu hình site đang dùng (`locale`, tiền tố route `rp`, `url`) do `SaolaPage::site()` truyền xuống |
| `__layout__` | Tiền tố layout của context hiện tại (`web.layouts.`) cho `@extends(__layout__ + 'site')` |
| `__component__` | Tiền tố component (`web.components.`) cho `@use __component__ + 'card' as Card` |
| `__module__` | Tiền tố module (`web.modules.`), dùng như `@use __module__ + 'todos.row' as TodoRow` |

## Từng bước: xử lý form nhập liệu an toàn cho cả Web & Native

1. Khai báo state ở đầu tệp:
   ```sao
   @state email: string = ''
   @state agreed: boolean = false
   ```
2. Nối từng ô nhập với state của nó bằng `@bind(...)`:
   ```sao
   <input type="email" @bind(email)>
   <input type="checkbox" @bind(agreed)>
   ```
   Muốn sửa giá trị trước khi lưu thì tự viết cả hai chiều:
   ```sao
   <input type="email" value="{{ email }}" @input(setEmail(event.target.value.trim()))>
   <input type="checkbox" :checked="agreed" @change(setAgreed(event.target.checked))>
   ```
   Sự kiện của component saola-ui đưa thẳng giá trị: `<TextField :value="email" @input(setEmail($event)) />`.
3. Tuyệt đối không đọc giá trị qua `document.getElementById(...)`: SwiftUI và Jetpack Compose không có DOM. Hãy đọc từ `@state`. Với form dài, `new FormData(event.currentTarget)` trong hàm xử lý `@submit` chạy được trên web, iOS, macOS và Android khi dùng `saola-compiler` từ 0.0.18 và `saola-native` từ 0.4.8.
