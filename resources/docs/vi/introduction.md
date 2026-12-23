---
title: Giới thiệu
description: Saola là gì, các ưu điểm về SSR, SPA hydration, chuẩn SEO, hiệu năng thực tế và cách triển khai linh hoạt từ Web, Tauri/Electron đến ứng dụng Native thuần.
---

# Giới thiệu

**Saola** là hệ sinh thái phát triển ứng dụng toàn diện xây dựng trên **Laravel for Rust**. Thay vì phải tách rời backend API, web SSR/SPA, app desktop và ứng dụng di động thành nhiều dự án rời rạc, Saola cho phép bạn viết toàn bộ sản phẩm trong **một bộ mã nguồn Rust + `.sao` duy nhất** — và **chỉ cài đúng những phần bạn cần**.

![Tổng quan hệ sinh thái Saola và 3 lộ trình áp dụng](/images/ecosystem-overview.svg)

## Vì sao chọn Saola? (6 ưu điểm cốt lõi)

1. **SSR tức thì + Hydrate thành SPA không nhấp nháy**:
   - Trên web, server Rust render sẵn HTML đầy đủ bằng **MiniJinja** ngay từ request đầu tiên (không trả HTML rỗng như CSR).
   - `@saolabs/client` sau đó hydrate trực tiếp trên DOM sẵn có — gắn listener và khôi phục `@state`/`@computed` mà **không cần Virtual DOM** hay dựng lại cây phần tử.
2. **Tối ưu SEO mặc định ngay từ kiến trúc**:
   - Mọi route web GET đều trả HTML thật cho máy tìm kiếm; hỗ trợ sẵn `@section('meta:title' | 'meta:description' | 'meta:canonical')`.
   - Tự động sinh `<link rel="alternate" hreflang="...">` cho đa ngôn ngữ, `/sitemap.xml`, `robots.txt` và thẻ `<a href>` chuẩn cho crawler.
3. **Năng suất kiểu Laravel trên nền tốc độ Rust (`saola-kit`)**:
   - Đầy đủ công cụ backend: đa context (`web`, `admin`, `api`), kiến trúc module (`SaolaModule`), `SaolaPage` có kiểm tra kiểu, Repository & Mask, phân quyền RBAC, Sanctum token, gửi Mail, migration và queue — biên dịch thành một binary Rust gọn nhẹ.
4. **An toàn URL, Route & Auth đồng bộ toàn hệ thống**:
   - Cấm viết cứng đường dẫn nội bộ; mọi điều hướng đi qua tên route (`href('todos.index')`).
   - Web SSR tự dùng **Cookie + CSRF**; các bản đóng gói (`sao-dist` cho SPA tĩnh, Tauri, Electron hoặc Native thuần) tự chuyển sang **Bearer token** lưu trong kho bảo mật của hệ điều hành.
5. **Tự do chọn nền tảng & giao diện (`saola-ui` là tùy chọn)**:
   - **Chỉ làm Web** hoặc **Web + Tauri/Electron**: dùng HTML/CSS thuần, Tailwind CSS hoặc bất kỳ hệ thống style nào — **không bắt buộc cài `saola-ui`**, không cần Xcode hay Android SDK.
   - **Làm App Native thuần (Zero WebView)**: thêm `saola-ui` + `saola-native` để biên dịch thẳng `.sao`, CSS và TypeScript sang **SwiftUI** (iOS/macOS), **Jetpack Compose** (Android) và **Rust desktop**.
6. **Gọn nhẹ & hiệu năng cao**:
   - Không mang theo gánh nặng Virtual DOM, giảm hơn một nửa dung lượng JS tải về và tiêu tốn CPU khởi tạo ít hơn nhiều lần so với các SPA framework phổ biến.

## Cơ chế SSR + Hydrate + SPA hoạt động ra sao?

![Luồng SSR MiniJinja + SPA Hydration so với CSR truyền thống](/images/ssr-hydration-flow.svg)

- **Lần truy cập đầu tiên (Cold load)**: Server Rust xử lý dữ liệu và render HTML hoàn chỉnh bằng MiniJinja. Trình duyệt hiển thị nội dung ngay (**0 API call thừa** sau khi tải trang), đồng thời bot tìm kiếm đọc được toàn bộ nội dung HTML.
- **Tương tác & chuyển trang (SPA)**: Sau khi hydrate tại chỗ, mỗi lần chuyển trang trong cùng context chỉ tải JSON envelope gọn nhẹ (`{ data, view?, auth?, i18n? }`) và cập nhật phản ứng tức thì trên DOM.

## Hiệu năng thực tế (Saola vs React 19 vs Vue 3 vs Astro 5)

Số liệu dưới đây được đo trên cùng một ứng dụng benchmark đầy đủ tính năng (cùng fixture, CSS và backend Laravel API thật; bản production nén gzip; trung vị nhiều lần chạy trên Chrome):

![So sánh hiệu năng Saola với React 19 và Vue 3](/images/benchmark-summary.svg)

### Tải trang lần đầu (Cold load, gzip)

| Chỉ số | Saola (SSR + Hydrate) | React 19 | Vue 3 | Astro 5 |
|---|---|---|---|---|
| **First Contentful Paint (`/`)** | **88 ms** | 100 ms | 92 ms | 60 ms |
| **Dung lượng JS truyền tải (gzip)** | **107.77 KB** | 228.23 KB | 190.57 KB | 5.41 KB |
| **Tổng tải trang chủ (gzip)** | **233.81 KB** | 316.28 KB | 278.61 KB | 100.69 KB |
| **JS Heap sau khi tải** | **2.81 MB** | 4.41 MB | 4.16 MB | 1.25 MB |
| **Script CPU time khởi tạo** | **1.44 ms** | 16.64 ms | 8.36 ms | 1.18 ms |
| **FCP trang dữ liệu 25 dòng (`/examples/grid`)** | **88 ms** | 96 ms | 112 ms | 60 ms |
| **Số API call thừa sau khi tải `/examples/grid`** | **0** | 1 | 1 | 1 |

### Tương tác & phản ứng DOM (trung vị `DOM cập nhật / frame tiếp theo`)

| Tác vụ | Saola | React 19 | Vue 3 | Astro 5 |
|---|---|---|---|---|
| **Home ♥ like ×500 (client)** | **0.1 / 16.7 ms** | 0.3 / 16.7 ms | 0.2 / 16.7 ms | 0.1 / 16.7 ms |
| **Todo add ×30 (Laravel API thật)** | **7.7 / 16.7 ms** | 13.0 / 16.7 ms | 13.6 / 16.7 ms | 13.7 / 16.7 ms |
| **Todo toggle ×30 (Laravel API thật)** | **7.5 / 16.7 ms** | 12.2 / 16.7 ms | 12.7 / 16.7 ms | 13.3 / 16.7 ms |
| **Đảo ngược 500 card ×5 (client)** | **2.7 / 27.3 ms** | 4.4 / 22.8 ms | 6.7 / 28.1 ms | 7.0 / 27.9 ms |

> Nguồn số liệu: `platform-benchmark/BENCHMARK_REPORT.md` (đo ngày 2026-11-21, production build, CPU ×1, Chrome 157, backend Laravel API thật).

## Một mã nguồn — nhiều nền tảng đích

![Một tệp .sao biên dịch ra Web, Desktop, iOS và Android](/images/hero-platforms.png)

| Tiêu chí | Mô hình tách rời truyền thống | Hệ sinh thái Saola |
|---|---|---|
| **Backend & API** | Viết riêng server API (Node/Go/PHP...) | Tích hợp sẵn trên **Laravel for Rust** (`saola-kit`) |
| **Web SEO & Tốc độ** | Tách riêng Next/Nuxt/Vite app | **MiniJinja SSR** ngay request đầu + **SPA hydrate** mượt mà |
| **App Desktop / WebView** | Tự nối Electron/Tauri & auth cho từng màn | Đóng gói bất kỳ context nào qua `sao-dist` (**Windows / macOS / Linux**) |
| **App Di động Native** | Chia đội React Native / Flutter / Swift + Kotlin | **Không WebView**: `.sao` dịch thẳng sang **SwiftUI** & **Jetpack Compose** |
| **Route, Auth & i18n** | Khai báo trùng lặp, dễ hardcode URL | Dùng chung tên route, tự đổi Cookie+CSRF / Bearer, chung kho `lang/` |

## Sáu trụ cột (chọn dùng theo nhu cầu)

| Thành phần | Vai trò | Khi nào cần? |
|---|---|---|
| **`saola-kit`** | Backend Rust, Contexts, `SaolaModule`, `SaolaPage`, SSR MiniJinja, Auth/RBAC, CLI `saola:*` | **Luôn có** (nền tảng trung tâm) |
| **Ngôn ngữ `.sao` & `rust-saoc`** | Viết view một lần (`@prop`, `@state`, `@computed`, template, TS chặt chẽ) và biên dịch đa đích | **Luôn có** khi dùng view `.sao` |
| **`@saolabs/client`** | Runtime trình duyệt: hydrate SSR, router history/hash, reactive state, HTTP & i18n | **Web, Tauri & Electron** |
| **`saola-ui`** | Bộ 77 thành phần giao diện thích ứng (`Theme`, `Scaffold`, `Button`, `Menu`...) | **Tùy chọn** cho Web/Tauri/Electron; **dùng cho Native thuần** |
| **`saola-tauri` / `@saolabs/electron`** | Cầu nối lưu token bảo mật OS và đóng gói web context thành app | **Khi đóng gói Tauri hoặc Electron** |
| **`saola-native`** | Runtime Swift, Kotlin & Rust desktop (`SaolaRouter`, `SaolaHttp`, Keychain, sinh trắc học...) | **Khi build Native thuần** (SwiftUI / Compose) |

## Ví dụ thực tế: vòng đời một màn hình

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
