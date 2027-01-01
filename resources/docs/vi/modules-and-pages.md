---
title: Module & Page
description: Hướng dẫn đầy đủ triển khai SaolaModule, đăng ký route theo context trong src/saola.rs và trả về SaolaPage cho cả SSR lẫn SPA/Native.
---

# Module & Page

Mỗi tính năng trên backend Saola được tổ chức thành một **module** cài đặt trait `SaolaModule`, chịu trách nhiệm đăng ký route theo từng context và trả về phản hồi qua `SaolaPage`.

## 1. Định nghĩa một `SaolaModule`

Tạo tệp `src/modules/todos/mod.rs`:

```rust
use laravel::http::{Request, Response};
use laravel::prelude::*;
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

pub struct Todos;

impl SaolaModule for Todos {
    fn name(&self) -> &'static str {
        "todos"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/todos", index)
                .name("todos.index")
                .page("web.modules.todos.index");

            ctx.get("/todos/{id}", show)
                .name("todos.show")
                .page("web.modules.todos.show");
        }
    }
}
```

## 2. Đăng ký context & module trong `src/saola.rs`

```rust
use saola_kit::SaolaServiceProvider;
use saola_kit::context::{ContextSpec, ContextTarget};

pub fn provider() -> SaolaServiceProvider {
    SaolaServiceProvider::new()
        .with_context(ContextSpec::new("web").with_target(ContextTarget::WebHydrate))
        .with_context(ContextSpec::new("api").with_prefix("/api").with_target(ContextTarget::Api))
        .with_module(crate::modules::home::Home)
        .with_module(crate::modules::todos::Todos)
}
```

- `ContextTarget::WebHydrate`: Render HTML SSR bằng MiniJinja ở lần tải đầu, rồi hydrate thành SPA.
- `ContextTarget::Api`: route JSON, không session và không có trang.
- Mọi route ngoài `api` **bắt buộc** gọi `.name(...)`; `saola-kit` tự thêm tiền tố context (ví dụ `web.todos.index`).
- `.page(...)` đứng sau `.name(...)`, cho client biết route mở view nào. Thêm `.client_middleware("auth")` ngay sau đó thì client chạy [middleware](client-overview) tên đó của bạn trước khi mở trang, ví dụ để đưa khách sang trang đăng nhập. Server vẫn phải tự kiểm tra.
- Context thứ hai có cùng màn hình, như `app`, cần tiền tố riêng và tên view riêng: cặp `web.modules.home.index` và `app.modules.home.index` trong `src/saola.rs` do `saola install` tạo là mẫu để làm theo.

### Đưa một giá trị cho mọi trang

`with_share` gửi một giá trị kèm theo mọi trang của website:

```rust
SaolaServiceProvider::new()
    .with_share("company.phone", |_request| Ok(Some(json!("1900 1234"))))
```

Đọc trong hàm: `App.shared('company.phone', '')`. Template không gọi được hàm này.

- Trả `Ok(None)` để bỏ giá trị đó ở request này.
- Trình duyệt đọc các giá trị này lúc trang vừa tải, không đọc lại mỗi lần chuyển màn. App SwiftUI và Compose không nhận được.
- Ai vào trang cũng thấy chúng, nên đừng đưa bí mật vào đây.

## 3. Xây dựng phản hồi với `SaolaPage`

`SaolaPage::new(context, view_key, data)` cung cấp các builder method sau:

| Phương thức | Tác dụng |
|---|---|
| `.title(str)` | Tiêu đề trang (`<title>`); view có `@section('meta:title', …)` thì section đó thắng |
| `.locale(str)` | Ngôn ngữ giao diện (`vi`, `en`, ...); mặc định theo `SAOLA_DEFAULT_LOCALE` |
| `.site(Value)` | Dữ liệu công khai dùng chung dưới tên `__site` trong view |
| `.auth(ClientAuthProjection)` | Trạng thái người dùng hiện tại (`APP_CONFIGS.shared.auth`) |
| `.auth_client(AuthClientConfig)` | Cấu hình endpoint cho `App.Auth.client` |
| `.auth_state(AuthState)` | Gắn cả `.auth(...)` và `.auth_client(...)` cùng lúc |
| `.revision(str)` | Phiên bản của bộ view đã biên dịch; client tự tải lại khi `X-Saola-View-Revision` đổi |
| `.respond(&request)` | Hoàn tất và trả `Response` phù hợp với loại request |

Ví dụ handler hoàn chỉnh:

```rust
async fn show(Params(id): Params<Uuid>, request: Request) -> laravel::Result<Response> {
    let todo = find_todo(id).await.or_abort(404)?;

    Ok(SaolaPage::new(
        "web",
        "web.modules.todos.show",
        json!({
            "todo": todo,
            "seo": {
                "canonical": format!("https://example.com/todos/{id}")
            }
        }),
    )
    .title(format!("{} — Saola", todo.title))
    .locale("vi")
    .respond(&request)
    .await)
}
```

## 4. Cơ chế tự nhận diện SSR vs JSON Envelope

Khi `.respond(&request).await` chạy:
- **Trình duyệt truy cập trực tiếp (GET thông thường)**: Nếu view đã có template MiniJinja biên dịch trong `resources/views/`, server render HTML đầy đủ vào `resources/views/_system/app.html` kèm `window.APP_CONFIGS` và thẻ `<script data-ref="saola-ssr">`. Chưa có template đã biên dịch thì server gửi khung trống và client tự vẽ trang.
- **Điều hướng SPA / Native `SaolaHttp`** (có header `X-Saola-Client`, `X-Sao-Response: json` hoặc `Accept: application/json`): Trả về JSON envelope `{ data, view, auth, locale, site }` (đánh dấu `X-Saola-Envelope: 1`), không render lại HTML toàn trang. `site` chỉ có khi bạn gọi `.site(...)`.
