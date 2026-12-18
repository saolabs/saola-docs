---
title: Module & Page
description: Cài đặt SaolaModule, đăng ký route có tên theo context và trả về phản hồi SaolaPage.
---

# Module & Page

Mỗi tính năng trên backend Saola được đóng gói thành một **module** cài đặt `SaolaModule`, chịu trách nhiệm đăng ký route theo context và trả trang qua `SaolaPage`.

## Định nghĩa một `SaolaModule`

```rust
use laravel::http::{Request, Response};
use laravel::prelude::*;
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

pub struct Docs;

impl SaolaModule for Docs {
    fn name(&self) -> &'static str {
        "docs"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if !ctx.is("web") {
            return;
        }
        ctx.get("/docs/{slug}", show)
            .name("docs.show")
            .page("web.modules.docs.show");
    }
}
```

Đăng ký module vào `src/saola.rs`:

```rust
SaolaServiceProvider::new()
    .with_context(ContextSpec::new("web").with_target(ContextTarget::WebHydrate))
    .with_module(Docs)
```

## Quy tắc đặt tên route

`saola-kit` tự động gắn tiền tố context cho tên route (`web.docs.show`). Mọi route ngoài `api` đều phải đặt `.name(...)` để template và `sao-dist` tra cứu chính xác.

## Trả về `SaolaPage`

```rust
async fn show(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    let page = content::load("vi", &slug).or_abort(404)?;
    Ok(SaolaPage::new("web", "web.modules.docs.show", json!({ "page": page }))
        .title(format!("{} — Saola", page.title))
        .locale("vi")
        .respond(&request)
        .await)
}
```

`SaolaPage::respond(&request)` tự nhận biết loại yêu cầu:

- **Trình duyệt truy cập trực tiếp (GET)**: Render template MiniJinja đã biên dịch vào `resources/views/_system/app.html` kèm dữ liệu `APP_CONFIGS` và `saola-ssr`.
- **SPA / `Accept: application/json` / Native `SaolaHttp`**: Trả về JSON envelope gọn gồm `view`, `data`, `title`, `locale`, `site`, `i18n` và `auth`.

### Bước tiếp theo

Tìm hiểu cơ chế render ở server và hydrate ở trình duyệt trong [SSR & Hydration](ssr).
