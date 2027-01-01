---
title: Phân quyền & Ma trận Route
description: Khai báo quyền một lần trên ContextRoutes với saola-permission, tự động chặn truy cập 401/403, điền ma trận quyền và ẩn liên kết người dùng không mở được.
---

# Phân quyền & Ma trận Route

Khi bật feature `permission` trên `saola-kit`, bạn khai báo phân quyền **một lần duy nhất** ngay tại `ContextRoutes`: Saola kiểm từng request (`401`/`403`/`200`) và ghi các route vào một ma trận quyền để trang quản trị và menu dùng.

## 1. Bật feature & cài đặt `PermissionSubject`

Thêm crate và feature của nó:

```bash
cargo add saola-permission
```

```toml
saola-kit = { version = "0.9", features = ["page", "tokens", "module", "permission"] }
```

Đăng ký provider trong `src/app.rs`, cạnh provider của bạn:

```rust
use saola_permission::PermissionServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(crate::saola::provider());
        providers.add(PermissionServiceProvider::new());
    })
```

Tạo các bảng của nó trong migration:

```rust
use laravel::db::Transaction;
use saola_permission::{PermissionTables, SubjectKeyType, create_permission_tables};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    create_permission_tables(tx, &PermissionTables::default(), SubjectKeyType::Uuid).await
}
```

Cho nó biết cách nhận ra model người dùng:

```rust
use saola_permission::{PermissionSubject, SubjectId};

impl PermissionSubject for User {
    fn permission_subject_id(&self) -> SubjectId {
        SubjectId::Text(self.id.to_string())
    }

    fn permission_subject_type(&self) -> &'static str {
        "User"
    }
}
```

Nếu `users.id` là số, dùng `SubjectKeyType::Int` trong migration, `.with_subject_key_type(SubjectKeyType::Int)` ở provider và `SubjectId::Int(self.id)` ở đây.

## 2. Khai báo quyền ngay trong `SaolaModule::routes`

Kết hợp `ctx.enforce_with::<User>()`, nhóm `ctx.require(...)` và `.permission(...)` trên từng tuyến:

```rust
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_permission::Operation;

pub struct CategoriesModule;

impl SaolaModule for CategoriesModule {
    fn name(&self) -> &'static str {
        "categories"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if !ctx.is("admin") {
            return;
        }
        ctx.enforce_with::<User>();

        // Context admin cần quyền Access; mỗi route cần thêm thao tác tương ứng
        ctx.require(&[Operation::Access], |ctx| {
            ctx.module("categories", "/categories", |m| {
                m.get("/", handlers::index)
                    .permission(&[Operation::Read])
                    .name("index");
                m.delete("/{id}", handlers::destroy)
                    .permission(&[Operation::Delete])
                    .name("delete");
                m.get("/open", handlers::open_to_admins)
                    .name("open");
            });
        });

        // Tuyến ngoài ctx.require() không bị chặn và không đưa vào ma trận
        ctx.module("public", "/public", |m| {
            m.get("/", handlers::public_info).name("index");
        });
    }
}
```

`.permission(...)` đứng trước `.name(...)`. `ctx.module_with("reports", "/reports", &[Operation::Access], |m| …)` khai thao tác cho cả một module.

## 3. Bạn nhận được gì

1. **Chặn truy cập tại runtime**: khách chưa đăng nhập nhận `401`; tài khoản thiếu quyền thao tác (`Operation`) nhận `403`.
2. **Ma trận quyền**: mọi route trong khối `ctx.require` hoặc có `.permission(...)` được liệt kê kèm thao tác nó cần, để trang quản trị phân vai trò theo module.

## 4. Ẩn liên kết người dùng không mở được

Server đằng nào cũng từ chối request, nhưng menu không nên mời mở trang đó. Hỏi trước khi render:

```rust
use saola_kit::context::router::SharedRouteIndex;
use saola_permission::{PermissionManager, RouteAccess};

async fn can_open(user: &User, route: &str) -> laravel::Result<bool> {
    let permissions = laravel::resolve::<SharedRouteIndex>().await?.permissions();
    let manager = laravel::resolve::<PermissionManager>().await?;
    RouteAccess::new(permissions, (*manager).clone())
        .can(route, Some(user), false, false)
        .await
}
```

Truyền kết quả cho view cùng dữ liệu trang, `json!({ "canCategories": can_open(&user, "admin.categories.index").await? })`, rồi bọc liên kết bằng `#if="canCategories"`. Route nằm ngoài ma trận tính là không mở được; muốn tính là mở được thì truyền `true` ở tham số thứ ba.

`RouteAccess::split(Some(user))` trả về tên mọi route người đó mở được; nhóm nào mở được trọn vẹn thì rút thành `admin.categories.*`.
