---
title: Repository, Phân trang & Mask dữ liệu
description: Chuẩn hóa phân trang offset/cursor (PageParams, PageResult, CursorParams) và ẩn dữ liệu nhạy cảm (Mask, PiiMask) trong saola-kit.
---

# Repository, Phân trang & Mask dữ liệu

Hai module `saola_kit::repository` và `saola_kit::masks` cung cấp sẵn cấu trúc phân trang đồng nhất và lớp chuyển đổi DTO an toàn, giúp API lẫn trang `.sao` không bao giờ làm rò rỉ cột nội bộ hay thông tin cá nhân (email, số điện thoại, khóa bí mật).

`masks` có sẵn. Phần phân trang cần bật feature `repository`: `cargo add saola-kit --features repository`.

## 1. Phân trang theo trang (`PageParams` & `PageResult`)

`PageParams` tự động chuẩn hóa giới hạn an toàn (`page >= 1`, `per_page` giới hạn trong `1..=100` theo `MAX_PER_PAGE`, mặc định `DEFAULT_PER_PAGE = 20`):

```rust
use saola_kit::repository::{PageParams, PageResult};

let params = PageParams::new(query.page.unwrap_or(1), query.per_page.unwrap_or(20));
let offset = params.offset();

let (items, total) = repo.list(offset, params.per_page).await?;
let result = PageResult::new(items, total, params);
```

Cấu trúc JSON trả ra từ `PageResult<T>`:

```json
{
  "items": [ ... ],
  "meta": {
    "page": 1,
    "per_page": 20,
    "total": 42,
    "last_page": 3,
    "has_more": true
  }
}
```

## 2. Phân trang theo con trỏ (`CursorParams`)

Dành cho danh sách cuộn vô tận trên mobile/web (`DEFAULT_CURSOR_LIMIT = 50`):

```rust
use saola_kit::repository::CursorParams;

let cursor = CursorParams::new(query.before, query.after, query.limit.unwrap_or(50));
```

## 3. Ánh xạ DTO an toàn (`Mask<T>`)

Biến đổi model database sang dữ liệu công khai bằng trait `Mask<T>`, `.mask_with::<M>()` và `mask_all`:

```rust
use laravel::str::Uuid;
use saola_kit::masks::{Mask, MaskExt, PiiMask, mask_all};
use serde::Serialize;

#[derive(Serialize)]
pub struct PublicUser {
    pub id: Uuid,
    pub name: String,
    pub masked_email: String,
}

pub struct PublicUserMask;

impl Mask<User> for PublicUserMask {
    type Output = PublicUser;

    fn mask(u: &User) -> Self::Output {
        PublicUser {
            id: u.id,
            name: u.name.clone(),
            masked_email: PiiMask::mask_email(&u.email),
        }
    }
}

// Một bản ghi hoặc danh sách
let dto = user.mask_with::<PublicUserMask>();
let list = mask_all::<User, PublicUserMask>(&users);
```

## 4. Tiện ích che PII & chuỗi bí mật (`PiiMask`)

| Hàm | Dữ liệu mẫu | Kết quả sau khi che |
|---|---|---|
| `PiiMask::mask_email` | `"alice@example.com"` | `"a***e@example.com"` |
| `PiiMask::mask_phone` | `"+84 912 345 678"` | `"+** *** **5 678"` |
| `PiiMask::mask_secret` | `"sk_live_123456"` | `"sk****56"` |
