---
title: Kiến trúc Modular
description: Tổ chức nghiệp vụ backend và route đa context thành từng đơn vị SaolaModule được quản lý bởi ModuleRegistry.
---

# Kiến trúc Modular

Saola khuyến khích cấu trúc **module theo chiều dọc tính năng** thay vì tách rời controller, route, service và view ở các thư mục rời rạc. Mỗi tính năng cài đặt trait `SaolaModule` trong Rust và sở hữu thư mục view `.sao` tương ứng.

## Cấu trúc thư mục theo module

Một dự án modular chuẩn đặt logic Rust song song với view `.sao` theo từng miền nghiệp vụ (`todos`, `billing`, `users`):

```text
src/
├── saola.rs                     # ContextSpec + SaolaServiceProvider + gắn module
└── modules/
    ├── mod.rs
    ├── auth/
    │   ├── mod.rs               # Cài đặt SaolaModule
    │   ├── handlers.rs          # Handler cho Web & API
    │   └── tokens.rs            # Cặp access/refresh TokenStore
    └── todos/
        ├── mod.rs               # SaolaModule + repository + handlers
        └── handlers.rs
resources/saola/
├── web/views/modules/
│   ├── auth/index.sao
│   └── todos/index.sao
└── admin/views/modules/
    └── todos/manage.sao
```

## Trait `SaolaModule`

`saola_kit::module::SaolaModule` tương ứng với mô hình module service provider trên Rust:

```rust
pub trait SaolaModule: Send + Sync + 'static {
    fn name(&self) -> &'static str;

    /// Context giao diện chính của module (mặc định "web").
    fn context(&self) -> &'static str { "web" }

    /// Độ ưu tiên đăng ký: số lớn hơn chạy trước.
    fn priority(&self) -> i32 { 0 }

    /// Đăng ký repository hoặc singleton vào Laravel Registrar.
    fn register(&self, _app: &mut Registrar) {}

    /// Khai báo route vào mọi context đã đăng ký (web, admin, api, subdomain...).
    fn routes(&self, _ctx: &mut ContextRoutes<'_>) {}

    /// Hook rút gọn cho web/api đơn lẻ.
    fn web_routes(&self, _route: &mut Router) {}
    fn api_routes(&self, _route: &mut Router) {}
}
```

## Cài đặt một module đa context

Một `TodosModule` duy nhất có thể đăng ký đồng thời màn hình web, trang admin và nhóm API JSON:

```rust
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use laravel::container::Registrar;

pub struct TodosModule;

impl SaolaModule for TodosModule {
    fn name(&self) -> &'static str {
        "todos"
    }

    fn priority(&self) -> i32 {
        10
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton::<TodosRepo, _>(|_| TodosRepo::default());
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        // Trang Web SSR/SPA công khai
        if ctx.is("web") {
            ctx.module("todos", "/todos", |m| {
                m.get("/", handlers::index)
                    .name("index")
                    .page("web.modules.todos.index");
            });
        }

        // Giao diện quản trị nội bộ
        if ctx.is("admin") {
            ctx.module("todos", "/todos", |m| {
                m.get("/", handlers::admin_index)
                    .name("manage")
                    .page("admin.modules.todos.manage");
            });
        }

        // API JSON dùng chung cho Web, Desktop và app Mobile native
        if ctx.is("api") {
            ctx.module("todos", "/todos", |m| {
                m.get("/", handlers::api_list).name("index");
                m.post("/", handlers::api_store).name("store");
                m.delete("/{id}", handlers::api_delete).name("delete");
            });
        }
    }
}
```

Tên route tự động nhận tiền tố context (`web.todos.index`, `admin.todos.manage`, `api.todos.store`) nên không bao giờ xung đột ngay cả khi hai context dùng chung đường dẫn `/todos`.

## Gắn module vào `src/saola.rs`

Đăng ký các module vào `SaolaServiceProvider`:

```rust
use saola_kit::SaolaServiceProvider;
use saola_kit::context::{ContextSpec, ContextTarget};

pub fn provider() -> SaolaServiceProvider {
    SaolaServiceProvider::new()
        .with_context(ContextSpec::new("web").with_target(ContextTarget::WebHydrate))
        .with_context(ContextSpec::new("admin").with_prefix("/admin").with_target(ContextTarget::WebHydrate))
        .with_context(ContextSpec::new("api").with_prefix("/api").with_target(ContextTarget::Api))
        .with_module(crate::modules::auth::AuthModule)
        .with_module(crate::modules::todos::TodosModule)
        .with_minijinja_helpers()
}
```

Khi khởi động, `ModuleRegistry`:
1. Sắp xếp các module theo `priority()` giảm dần, sau đó theo `name()` tăng dần.
2. Chạy `module.register(app)` cho toàn bộ module trước để các dependency sẵn sàng.
3. Gọi `module.routes(ctx)` qua mọi `ContextSpec` đã khai báo, cùng `web_routes` / `api_routes` nếu có.

## Dùng chung backend module cho nhiều app đóng gói

Nhờ tách bạch route `api.*` và các trang `.page("<ctx>.modules.<feature>.<view>")`, nhiều sản phẩm đóng gói trong `sao.config.json` (ví dụ `main`, `admin`, `mobile`) có thể gọi chung một server Rust trong khi vẫn biên dịch bộ giao diện riêng biệt.

### Bước tiếp theo

Tìm hiểu sâu về context tại [Contexts](contexts), phân quyền route tại [Phân quyền & Ma trận Route](permissions), hoặc chi tiết handler trong [Module & Trang](modules-and-pages).
