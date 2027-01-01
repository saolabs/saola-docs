---
title: Repositories, Pagination & Data Masks
description: Standardized offset/cursor pagination (PageParams, PageResult, CursorParams) and DTO/PII masking (Mask, PiiMask) in saola-kit.
---

# Repositories, Pagination & Data Masks

`saola_kit::repository` and `saola_kit::masks` provide lightweight building blocks so APIs and page handlers share consistent pagination shapes and never leak raw emails, phone numbers, secrets, or internal database fields.

`masks` is on by default. Add the `repository` feature for pagination: `cargo add saola-kit --features repository`.

## 1. Offset pagination (`PageParams` & `PageResult`)

`PageParams` clamps bounds safely (`page >= 1`, `per_page` clamped between `1` and `MAX_PER_PAGE = 100`, defaulting to `DEFAULT_PER_PAGE = 20`):

```rust
use saola_kit::repository::{PageParams, PageResult};

let params = PageParams::new(query.page.unwrap_or(1), query.per_page.unwrap_or(20));
let offset = params.offset();

let (items, total) = repo.list(offset, params.per_page).await?;
let result = PageResult::new(items, total, params);
```

`PageResult<T>` serializes as:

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

## 2. Cursor pagination (`CursorParams`)

For infinite scroll feeds or large tables on mobile/web, use `CursorParams` (`DEFAULT_CURSOR_LIMIT = 50`):

```rust
use saola_kit::repository::CursorParams;

let cursor = CursorParams::new(query.before, query.after, query.limit.unwrap_or(50));
```

## 3. Typed response masks (`Mask<T>`)

Project internal models into safe public DTOs using `Mask<T>`, `.mask_with::<M>()`, and `mask_all`:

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

// Single item or slice
let dto = user.mask_with::<PublicUserMask>();
let list = mask_all::<User, PublicUserMask>(&users);
```

## 4. Built-in PII & secret helpers (`PiiMask`)

| Helper | Example input | Masked output |
|---|---|---|
| `PiiMask::mask_email` | `"alice@example.com"` | `"a***e@example.com"` |
| `PiiMask::mask_phone` | `"+84 912 345 678"` | `"+** *** **5 678"` |
| `PiiMask::mask_secret` | `"sk_live_123456"` | `"sk****56"` |
