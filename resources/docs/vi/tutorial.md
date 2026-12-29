---
title: Hướng dẫn từng bước
description: Từ dự án trống tới trang ghi chú có SSR, gọi API bằng tên route, chạy được trên máy.
---

# Hướng dẫn từng bước

Bài hướng dẫn này xây dựng một trang ghi chú: server render danh sách và thêm mục qua form mà không tải lại trang. Chuẩn bị công cụ theo [Cài đặt](installation).

## 1. Tạo dự án

```bash
laravel new notes-app --rust
cd notes-app
```

```bash
cargo add saola-kit --features page,tokens
```

Đăng ký provider trong `src/app.rs`, ngay sau `Application::configure()`:

```rust
.with_providers(|providers| {
    providers.add(saola_kit::SaolaServiceProvider::new());
})
```

## 2. Sinh khung ứng dụng

```bash
saola install
```

`saola install` tạo `src/saola.rs`, các context, màn hình mẫu, khung HTML `resources/views/_system/app.html` và điểm vào cho trình duyệt `resources/js/web.ts` do Vite đóng gói.

## 3. Viết module

Tạo `src/modules/mod.rs` với một dòng `pub mod notes;`, thêm `mod modules;` vào `src/lib.rs`, rồi tạo `src/modules/notes.rs`. Dữ liệu giữ trong bộ nhớ cho gọn; ứng dụng thật dùng model và migration.

```rust
use std::sync::Mutex;

use laravel::http::{Request, Response};
use laravel::prelude::*;
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

// Demo storage: gone on restart. Use a model and a migration in a real app.
static NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[laravel::input]
pub struct NewNote {
    title: String,
}

pub struct Notes;

impl SaolaModule for Notes {
    fn name(&self) -> &'static str {
        "notes"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/notes", page).name("notes.index").page("web.modules.notes.index");
            ctx.post("/notes", store).name("notes.store");
        }
    }
}

async fn page(request: Request) -> laravel::Result<Response> {
    let notes = NOTES.lock().unwrap().clone();
    Ok(SaolaPage::new("web", "web.modules.notes.index", json!({ "notes": notes }))
        .title("Notes")
        .respond(&request)
        .await)
}

async fn store(request: Request) -> laravel::Result<Json<Vec<String>>> {
    let input: NewNote = request.json()?;
    let mut notes = NOTES.lock().unwrap();
    notes.push(input.title);
    Ok(Json(notes.clone()))
}
```

Đăng ký module trong `src/saola.rs`, sau `.with_module(Home)`:

```rust
.with_module(crate::modules::notes::Notes)
```

## 4. Viết view

Tạo `resources/saola/web/views/modules/notes/index.sao`:

```sao
@props { notes: string[] = [] }
@state items: string[] = notes
@state title: string = ''

<script setup lang="ts">
    async function add(): Promise<void> {
        const res = await App.Http.post(App.Router.href('web.notes.store'), { title })
        if (res.status) {
            setItems(res.data)
            setTitle('')
        }
    }
</script>

<template>
    <div class="screen">
        <h1 class="title">Notes</h1>
        <form @submit.prevent(add())>
            <input type="text" @bind(title)>
            <button type="submit" class="btn">Add</button>
        </form>
        <ul>
            <li #foreach="items as item">{{ item }}</li>
        </ul>
        <a href="{{ href('web.home') }}">Home</a>
    </div>
</template>
```

- Route khai `.name("notes.store")`, view gọi `web.notes.store`: context được gắn vào tên. View không viết đường dẫn.
- `@props` nhận dữ liệu server gửi; `@state` giữ bản thay đổi được.
- `res.status` là `true` khi thành công; mã lỗi HTTP được ném ra thành `Error`.
- `@bind(title)` ràng buộc hai chiều với ô nhập.

## 5. Cấu hình, build, chạy

```bash
saola config:init --preset default --name Notes --id com.example.notes
```

```bash
saola add web
```

```bash
saola build web
```

Skeleton lưu phiên và cache trong Postgres. Cách chuẩn: đặt `DATABASE_URL` trong `.env` rồi `cargo run -- migrate`. Chỉ để chạy thử bài này thì không cần database:

```bash
SESSION_DRIVER=cookie CACHE_STORE=memory cargo run -- serve --host 127.0.0.1 --port 8000
```

Khi còn sửa tiếp, `npm run dev` chạy server và biên dịch lại view cùng tài nguyên mỗi lần lưu.

Mở `http://127.0.0.1:8000/notes`, thêm vài mục rồi tải lại trang: danh sách được render sẵn từ server.
