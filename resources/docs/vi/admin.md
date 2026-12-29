---
title: Khu quản trị (saola-admin)
description: Settings, Resource/CRUD, media, ngôn ngữ và giao diện quản trị dùng chung; phần nào thuộc gói, phần nào thuộc dự án.
---

# Khu quản trị (`saola-admin`)

`saola-admin` là gói khu quản trị dùng chung cho ứng dụng Saola trên Laravel for Rust: crate Rust cho phần server, cùng nguồn giao diện `.sao` + TypeScript/CSS.

## Gói có gì

| Phần | Nội dung |
|---|---|
| Settings | Registry, schema, lưu trong database, API JSON có revision |
| Resource / CRUD | Danh sách, form, lọc, sắp, phân trang, thao tác hàng loạt, revision, audit, phân quyền bản ghi |
| Media | Thư viện tệp, kiểm chữ ký nhị phân khi upload, xoá mềm |
| Ngôn ngữ | Chính sách locale, xuất → xem trước → nháp → xuất bản |
| Giao diện | Hai theme `classic` và `material`, controller client `App.Admin` |

## Cài crate

```bash
cargo add saola-admin --features database-postgres
```

Giao diện không chép vào dự án: `saola compile` trộn nguồn của gói (mặc định ở thư mục anh em `../saola-admin`, đổi bằng `SAOLA_ADMIN_DIR`) với view riêng của dự án. Khai báo ở `serverViews.contexts.admin` trong [sao.config.json](configuration); cần `@saolabs/builder` từ 1.18.

## Ranh giới gói và dự án

| Gói giữ | Dự án cung cấp |
|---|---|
| View, TypeScript, CSS của theme; hợp đồng JSON; khoá lang `admin.*` | Model `User` và guard, quyền (`ResourceAuthorizer`, `RecordGuard`) |
| Khung, trang Settings, media, ngôn ngữ | Menu, nhóm Settings, định nghĩa resource, màn nghiệp vụ riêng |
| Tên view `admin.pages.*` | URL, tên route, middleware, migration các bảng `saola_*` |

Dự án hiện thực trait `saola_admin::panel::AdminHost` một lần, rồi gọi `panel::page`, `panel::home`, `panel::settings_show` từ handler của mình.

## Ghi đè giao diện

Thứ tự ưu tiên tăng dần:

1. `themes/<theme>/views/**` của gói.
2. `resources/saola/admin/themes/<theme>/views/**` của dự án: ghi đè view cùng đường dẫn.
3. `resources/saola/admin/views/**` của dự án: view riêng cho mọi theme.

Chọn theme trong `resources/saola/admin/context.manifest.json`:

```json
{ "context": "admin", "contract": 1, "defaultTheme": "material" }
```

`resources/js/app.ts` import `@sao/admin/themes/<theme>/app/bundle`, theme phải trùng `defaultTheme`.
