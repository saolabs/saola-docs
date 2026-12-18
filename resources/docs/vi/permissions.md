---
title: Phân quyền & Ma trận Route
description: Khai báo quyền một lần trên ContextRoutes với saola-permission, tự động chặn truy cập 401/403, điền ma trận quyền và lọc liên kết client.
---

# Phân quyền & Ma trận Route

Khi bật feature `permission` trên `saola-kit`, bạn khai báo phân quyền **một lần duy nhất** ngay tại `ContextRoutes`: Saola tự động kiểm soát truy cập HTTP (`401`/`403`/`200`), điền đầy đủ bảng ma trận quyền (`PermissionTables`) và lọc danh sách liên kết xuất sang client theo quyền người dùng đang đăng nhập.

## 1. Bật feature & cài đặt `PermissionSubject`

Khai báo trong `Cargo.toml`:

```toml
saola-kit = { version = "0.6", features = ["page", "tokens", "module", "permission"] }
```

Cài đặt trait `PermissionSubject` cho model người dùng:

```rust
use saola_permission::{PermissionSubject, SubjectId};

impl PermissionSubject for User {
    fn permission_subject_id(&self) -> SubjectId {
        SubjectId::Int(self.id)
    }

    fn permission_subject_type(&self) -> &'static str {
        "App\\Models\\User"
    }
}
```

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

## 3. Ba tác dụng tự động

1. **Chặn truy cập tại runtime**: khách chưa đăng nhập nhận `401`; tài khoản thiếu quyền thao tác (`Operation`) nhận `403`.
2. **Điền ma trận quyền**: mọi route trong khối `ctx.require` / `.permission(...)` tự đăng ký vào `PermissionManager` để trang quản trị phân vai trò theo module.
3. **Lọc liên kết xuất ra client**: danh sách liên kết trong cấu hình boot tự loại bỏ các route mà người dùng hiện tại không có quyền, tránh hiện menu sai trên giao diện.

### Bước tiếp theo

Xem cách chuẩn hóa phân trang và che dữ liệu nhạy cảm ở [Repository, Phân trang & Mask dữ liệu](repositories-and-masks).
