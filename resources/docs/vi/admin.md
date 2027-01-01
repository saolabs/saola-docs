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

Bản 0.5 cần `laravel-rust` 0.7 và `saola-kit` 0.9.

Crate mang theo cả giao diện, và `saola compile` trộn phần đó với view của dự án. Không phải chép gì: một liên kết tên `.saola-admin` (đừng đưa vào git) trỏ tới crate mà Cargo đã tải. Tạo nó bằng một script nhỏ:

```bash
#!/usr/bin/env bash
# scripts/link-admin.sh: point .saola-admin at the copy of saola-admin in Cargo.lock
set -euo pipefail
cd "$(dirname "$0")/.."
dir="${SAOLA_ADMIN_DIR:-$(cargo metadata --format-version 1 --locked | node -e '
  const { packages } = JSON.parse(require("fs").readFileSync(0, "utf8"))
  const { manifest_path } = packages.find((p) => p.name === "saola-admin")
  console.log(require("path").dirname(manifest_path))')}"
ln -sfn "$(cd "$dir" && pwd)" .saola-admin
```

Gọi script này trước mọi bước đọc giao diện: `predev`, `prebuild:sao`, `prebuild` và `precheck` trong `package.json`. Muốn sửa một bản của gói ngay trên máy thì đặt `SAOLA_ADMIN_DIR=../saola-admin` cho lệnh đó.

Sau đó liệt kê các nguồn trong [sao.config.json](configuration), gói đứng trước. Thư mục đứng sau thắng:

```json
{
  "serverViews": {
    "contexts": {
      "admin": [
        ".saola-admin/resources/saola/admin/themes/{theme}/views",
        "resources/saola/admin/themes/{theme}/views",
        "resources/saola/admin/views"
      ]
    }
  }
}
```

Trong `vite.config.ts` và `tsconfig.json`, trỏ tên import `@sao/admin` tới `.saola-admin/resources/saola/admin`.

## Ranh giới gói và dự án

| Gói giữ | Dự án cung cấp |
|---|---|
| View, TypeScript, CSS của theme; hợp đồng JSON; tên các khoá lang `admin.*` | Model `User` và guard, quyền (`ResourceAuthorizer`, `RecordGuard`) |
| Khung, trang Settings, media, ngôn ngữ | Menu, nhóm Settings, định nghĩa resource, màn nghiệp vụ riêng, và chữ của các khoá đó trong `lang/<locale>/admin.json` |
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
