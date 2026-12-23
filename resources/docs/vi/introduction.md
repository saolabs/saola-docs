---
title: Giới thiệu
description: Tổng quan hệ sinh thái Saola, các ưu điểm nổi bật (SSR, SPA hydration, SEO, bảo mật route/auth) và cách chọn đúng mảnh ghép từ Web đến Tauri/Electron và Native thuần.
---

# Giới thiệu

Saola là hệ sinh thái phát triển ứng dụng toàn diện xây trên **Laravel for Rust**. Thay vì phải ghép nối rời rạc giữa backend API, web frontend SSR/SPA, app desktop và ứng dụng iOS/Android, Saola cho phép bạn xây dựng sản phẩm trong **một bộ mã nguồn Rust + `.sao` duy nhất** — và **chọn đúng những mảnh ghép bạn cần** (chỉ làm Web, bọc app bằng Tauri/Electron, hay biên dịch Native thuần).

## Ưu điểm nổi bật của hệ sinh thái Saola

- **SSR tức thì + Hydrate thành SPA mượt mà**: Trên web, Rust render sẵn HTML đầy đủ bằng **MiniJinja** ngay từ byte đầu tiên để trang hiện ra ngay lập tức. Sau đó `@saolabs/client` gắn sự kiện và khôi phục state trực tiếp trên DOM sẵn có (không nhấp nháy, không cần Virtual DOM nặng nề) để chuyển sang trải nghiệm SPA mượt mà.
- **Tối ưu SEO mặc định**: Mọi route web GET đều trả HTML thật cho máy tìm kiếm; hỗ trợ sẵn `@section('meta:title' | 'meta:description' | 'meta:canonical')`, thẻ `hreflang` cho đa ngôn ngữ, `/sitemap.xml`, `robots.txt` và thẻ `<a href>` chuẩn.
- **Năng suất kiểu Laravel trên nền tốc độ Rust (`saola-kit`)**: Tổ chức ứng dụng theo context (`web`, `admin`, `api`), kiến trúc module (`SaolaModule`), `SaolaPage` có kiểm tra kiểu, Repository & Mask, phân quyền RBAC, token Sanctum, gửi Mail, migration và queue — đóng gói thành một binary Rust gọn nhẹ.
- **An toàn URL, Route & Auth đồng bộ**: Cấm viết cứng đường dẫn nội bộ; mọi liên kết đi qua tên route (`href('todos.index')`). Bản web SSR dùng Cookie + CSRF, còn bản đóng gói (`sao-dist` cho SPA tĩnh, Tauri, Electron hoặc Native) tự động chuyển sang Bearer token lưu trong kho bảo mật hệ điều hành.
- **Tự do chọn nền tảng đích — áp dụng từng bước**:
  - **Chỉ Web**: SSR + SPA + SEO (hoặc xuất static SPA bằng `sao-dist`). Không cần cài Xcode, Android SDK hay `saola-ui`.
  - **Web + Desktop/Mobile qua Tauri hoặc Electron**: Đóng gói lại chính context web bằng `sao-dist` kèm kho bảo mật OS (`saola-tauri` / `@saolabs/electron`), giữ nguyên toàn bộ HTML/CSS/Tailwind đã viết.
  - **Native thuần (Không WebView)**: Biên dịch thẳng `.sao`, CSS và TypeScript sang **SwiftUI** (iOS & macOS), **Jetpack Compose** (Android) và **Rust desktop** (`saola-native` + `saola-ui`).
- **Không ép buộc `saola-ui` cho Web & Tauri/Electron**: Nếu chỉ làm Web hoặc đóng gói bằng Tauri/Electron, bạn hoàn toàn có thể dùng HTML/CSS thuần, Tailwind hoặc bất kỳ CSS framework nào. Chỉ khi muốn dùng bộ 77 thành phần thích ứng có sẵn hoặc biên dịch sang **Native thuần**, bạn mới cần thêm `saola-ui`.

## So sánh nhanh với mô hình truyền thống

| Tiêu chí | Mô hình tách rời truyền thống | Hệ sinh thái Saola |
|---|---|---|
| Backend & API | Viết riêng server API (Node/Go/PHP...) | Tích hợp sẵn trên **Laravel for Rust** (`saola-kit`) |
| Web SEO & Tốc độ | Tách riêng Next/Nuxt/Vite app | **MiniJinja SSR** ngay request đầu + **SPA hydrate** mượt mà |
| App Desktop / WebView | Tự nối Electron/Tauri & auth cho từng màn | Đóng gói bất kỳ context nào qua `sao-dist` (**Windows / macOS / Linux**) |
| App Di động Native | Chia đội React Native / Flutter / Swift + Kotlin | **Không WebView**: `.sao` dịch thẳng sang **SwiftUI** & **Jetpack Compose** |
| Route, Auth & i18n | Khai báo trùng lặp, dễ hardcode URL | Dùng chung tên route, tự đổi Cookie+CSRF / Bearer, chung kho `lang/` |

## Sáu trụ cột (chọn dùng theo nhu cầu)

| Thành phần | Vai trò | Khi nào cần? |
|---|---|---|
| **`saola-kit`** | Backend Rust, Contexts, `SaolaModule`, `SaolaPage`, SSR MiniJinja, Auth/RBAC, CLI `saola:*` | **Luôn có** (nền tảng trung tâm) |
| **Ngôn ngữ `.sao` & `rust-saoc`** | Viết view một lần (`@prop`, `@state`, `@computed`, template, TS chặt chẽ) và biên dịch đa đích | **Luôn có** khi dùng view `.sao` |
| **`@saolabs/client`** | Runtime trình duyệt: hydrate SSR, router history/hash, reactive state, HTTP & i18n | **Web, Tauri & Electron** |
| **`saola-ui`** | Bộ 77 thành phần giao diện thích ứng (`Theme`, `Scaffold`, `Button`, `Menu`...) | **Tùy chọn** cho Web/Tauri/Electron; **dùng cho Native thuần** |
| **`saola-tauri` / `@saolabs/electron`** | Cầu nối lưu token bảo mật OS và đóng gói web context thành app | **Khi đóng gói Tauri hoặc Electron** |
| **`saola-native`** | Runtime Swift, Kotlin & Rust desktop (`SaolaRouter`, `SaolaHttp`, Keychain, sinh trắc học...) | **Khi build Native thuần** (SwiftUI / Compose) |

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

Với Web hoặc Tauri/Electron, bạn có thể dùng thẻ HTML/CSS thuần hoặc `saola-ui`. Ví dụ dưới đây dùng `saola-ui` để chạy được cả trên Web lẫn Native thuần:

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

- Xem hướng dẫn cài đặt theo đúng nhu cầu (**Chỉ Web**, **Web + Tauri/Electron**, hoặc **Native thuần**) tại [Cài đặt](installation).
- Xem tổng quan kiến trúc tại [Kiến trúc hệ thống](architecture) và [SSR & Hydration](ssr).
- Nắm cách Rust tổ chức ứng dụng qua [Contexts](contexts) và [Quy tắc URL & Route](url-and-routes).
- Học cú pháp view trong [Cấu trúc tệp .sao](sao-file), sau đó khám phá [Saola UI](saola-ui), [Desktop](desktop) và [App Native](native).
