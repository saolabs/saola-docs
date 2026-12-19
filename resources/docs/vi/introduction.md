---
title: Giới thiệu
description: Saola là gì và cách một bộ mã nguồn Rust + .sao duy nhất biên dịch thành web SSR/SPA, app desktop và app native iOS & Android.
---

# Giới thiệu

Saola là hệ sinh thái phát triển ứng dụng toàn diện xây trên **Laravel for Rust**. Thay vì phải tách rời mã nguồn cho backend API, web frontend, desktop wrapper và ứng dụng iOS/Android, bạn xây dựng toàn bộ sản phẩm trong **một bộ mã nguồn Rust + `.sao` duy nhất**.

## Vì sao một bộ mã nguồn?

| Tiêu chí | Mô hình tách rời truyền thống | Hệ sinh thái Saola |
|---|---|---|
| Backend & API | Viết riêng server API (Node/Go/PHP...) | Tích hợp sẵn trên **Laravel for Rust** (`saola-kit`) |
| Web SEO & Tốc độ | Tách riêng Next/Nuxt/Vite app | **MiniJinja SSR** ngay request đầu + **SPA hydrate** mượt mà |
| App Di động | Chia đội React Native / Flutter / Swift + Kotlin | **Không WebView**: `.sao` dịch thẳng sang **SwiftUI** & **Jetpack Compose** |
| App Desktop | Tự nối Electron/Tauri cho từng màn hình | Đóng gói cùng context qua `sao-dist` (**Windows / macOS / Linux**) |
| Route, Auth & i18n | Khai báo trùng lặp, dễ hardcode URL | Dùng chung tên route, tự đổi Cookie+CSRF / Bearer, chung kho `lang/` |

## Sáu trụ cột của Saola

1. **`saola-kit` (Backend Rust & Contexts)** — Tổ chức ứng dụng theo context (`web`, `admin`, `api`), module hóa tính năng (`SaolaModule`), phản hồi trang `SaolaPage`, Repository/Mask, phân quyền RBAC, token Sanctum, gửi Mail và bộ lệnh `saola:*`.
2. **Ngôn ngữ view `.sao`** — Viết mỗi màn hình một lần với khai báo tường minh `@use`, `@prop`, `@state`, `@computed`, template quen thuộc và tập con TypeScript chặt chẽ.
3. **`rust-saoc` (`saola-compiler`)** — Trình biên dịch duy nhất sinh ra **MiniJinja** (SSR), **TypeScript/JS** (SPA trình duyệt), **SwiftUI** (iOS & macOS) và **Jetpack Compose** (Android).
4. **`saola-ui`** — Bộ 76 thành phần giao diện thích ứng (`Theme`, `Scaffold`, `Button`, `TextField`, `SearchField`, `Menu`, `Modal`, `NavBar`...) từ một đặc tả JSON dùng chung cho Web, SwiftUI, Compose và Rust desktop.
5. **`@saolabs/client` (Web Runtime)** — Runtime trình duyệt gọn nhẹ đảm nhiệm hydrate SSR, router history/hash, state phản ứng, dịch vụ HTTP và đa ngôn ngữ.
6. **`saola-native` (Native Runtime & Bridges)** — Thư viện Swift, Kotlin và Rust cung cấp `SaolaRouter`, `SaolaHttp`, Keychain/EncryptedPrefs, sinh trắc học, camera, chọn tệp và `jsmod`.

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

### Bước 3: Biên dịch & phát hành mọi nền tảng

```bash
cargo run -- saola:build web          # Web SSR MiniJinja + gói SPA Vite
cargo run -- saola:build main:desktop # App Desktop (Windows / macOS / Linux)
cargo run -- saola:build main:ios     # App SwiftUI native thuần cho iOS
cargo run -- saola:build main:android # App Jetpack Compose native thuần cho Android
```

## Lộ trình đọc tài liệu đề xuất

- Xem tổng quan kiến trúc ở [Kiến trúc hệ thống](architecture) và khởi tạo dự án ở [Cài đặt](installation).
- Nắm cách Rust tổ chức ứng dụng qua [Contexts](contexts) và [Quy tắc URL & Route](url-and-routes).
- Học cú pháp view trong [Cấu trúc tệp .sao](sao-file), sau đó khám phá [Saola UI](saola-ui) và [App Native](native).
