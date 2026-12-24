---
title: Giới thiệu
description: Tổng quan kỹ thuật về hệ sinh thái Saola: kiến trúc 6 trụ cột, luồng SSR/SPA hydration và vòng đời một màn hình từ Rust đến Web, Desktop và Native.
---

# Giới thiệu

**Saola** là hệ sinh thái phát triển ứng dụng toàn diện xây dựng trên **Laravel for Rust**, cho phép bạn phát triển backend và giao diện người dùng trong **một bộ mã nguồn Rust + `.sao` duy nhất**, đồng thời **chỉ cài đúng các tầng bạn cần** cho Web, Tauri/Electron hoặc Native thuần.

![Tổng quan hệ sinh thái Saola và 3 lộ trình áp dụng](/images/ecosystem-overview.svg)

## Sáu trụ cột (chọn dùng theo nhu cầu)

| Thành phần | Vai trò | Khi nào cần? |
|---|---|---|
| **`saola-kit`** | Backend Rust, Contexts (`web`, `admin`, `api`), `SaolaModule`, `SaolaPage`, SSR MiniJinja, Auth/RBAC, CLI `saola:*` | **Luôn có** (nền tảng trung tâm) |
| **Ngôn ngữ `.sao` & `rust-saoc`** | Viết view một lần (`@prop`, `@state`, `@computed`, template, TS chặt chẽ) và biên dịch đa đích | **Luôn có** khi dùng view `.sao` |
| **`@saolabs/client`** | Runtime trình duyệt: hydrate SSR, router history/hash, reactive state, HTTP & i18n | **Web, Tauri & Electron** |
| **`saola-ui`** | Bộ 77 thành phần giao diện thích ứng (`Theme`, `Scaffold`, `Button`, `Menu`...) từ một đặc tả JSON | **Tùy chọn** cho Web/Tauri/Electron; **dùng cho Native thuần** |
| **`saola-tauri` / `@saolabs/electron`** | Cầu nối lưu token bảo mật OS và đóng gói web context thành app | **Khi đóng gói Tauri hoặc Electron** |
| **`saola-native`** | Runtime Swift, Kotlin & Rust desktop (`SaolaRouter`, `SaolaHttp`, Keychain, sinh trắc học...) | **Khi build Native thuần** (SwiftUI / Compose) |

## Cơ chế SSR + Hydrate + SPA

![Luồng SSR MiniJinja + SPA Hydration so với CSR truyền thống](/images/ssr-hydration-flow.svg)

1. **Lần truy cập đầu tiên (SSR)**: Server Rust render sẵn HTML đầy đủ bằng MiniJinja kèm `@section('meta:...')`, `hreflang`, `/sitemap.xml` và `robots.txt` chuẩn SEO. Trình duyệt hiển thị ngay nội dung mà không cần gọi thêm API.
2. **Hydrate tại chỗ**: `@saolabs/client` gắn listener sự kiện và khôi phục `@state`/`@computed` trực tiếp lên DOM sẵn có (không dùng Virtual DOM).
3. **Điều hướng SPA & Đóng gói**: Chuyển trang trong cùng context chỉ tải JSON envelope (`{ data, view?, auth?, i18n? }`). Khi đóng gói bằng `sao-dist` (SPA tĩnh, Tauri, Electron hoặc Native), client tự động chuyển từ **Cookie + CSRF** sang **Bearer token** lưu trong kho bảo mật hệ điều hành.

## Vòng đời một màn hình

### Bước 1: Đăng ký module & route có tên trong Rust

```rust
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

pub struct Todos;

impl SaolaModule for Todos {
    fn name(&self) -> &'static str { "todos" }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/todos", index)
                .name("todos.index")
                .page("web.modules.todos.index");
        }
    }
}
```

### Bước 2: Viết view `.sao` một lần duy nhất

Với Web hoặc Tauri/Electron, bạn có thể viết thẻ HTML/CSS thuần hoặc Tailwind. Ví dụ dưới đây dùng `saola-ui` để chạy được cả trên Web lẫn Native thuần:

```sao
@use saolaui::{ Surface, TextField, Button }

@prop initialTodos: Todo[] = []
@state todos: Todo[] = initialTodos
@state draft: string = ''

<script setup lang="ts">
function addTodo(): void {
    const title = draft.trim()
    if (!title) return
    setTodos([...todos, { id: Date.now(), title }])
    setDraft('')
}
</script>

<template>
    <Surface padding="md" shape="lg" :border="true">
        <form @submit.prevent(addTodo())>
            <TextField placeholder="Việc mới" :value="draft" @input(setDraft($event)) />
            <Button variant="filled" @click(addTodo())>Thêm</Button>
        </form>
        <ul>
            <li #foreach="todos as todo" #key="todo.id">{{ todo.title }}</li>
        </ul>
    </Surface>
</template>
```

### Bước 3: Biên dịch theo đúng đích bạn chọn

```bash
cargo run -- saola:build web          # Web SSR MiniJinja + gói SPA Vite
cargo run -- saola:build main:desktop # App Desktop (Tauri/Electron hoặc Rust native)
cargo run -- saola:build main:ios     # App iOS (Tauri hoặc SwiftUI native thuần)
cargo run -- saola:build main:android # App Android (Tauri hoặc Jetpack Compose native thuần)
```

## Lộ trình đọc tài liệu đề xuất

- Chọn lộ trình cài đặt phù hợp (**Chỉ Web**, **Web + Tauri/Electron**, hoặc **Native thuần**) tại [Cài đặt](installation).
- Xem kiến trúc chi tiết tại [Kiến trúc hệ thống](architecture) và [SSR & Hydration](ssr).
- Nắm cách Rust tổ chức ứng dụng qua [Contexts](contexts) và [Quy tắc URL & Route](url-and-routes).
- Học cú pháp view trong [Cấu trúc tệp .sao](sao-file), sau đó khám phá [Saola UI](saola-ui), [Desktop](desktop) và [App Native](native).
