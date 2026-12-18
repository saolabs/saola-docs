---
title: Components
description: Tạo component .sao tái sử dụng với props có kiểu, slot, sự kiện tuỳ chỉnh và CSS tương thích native.
---

# Components

Component giúp chia nhỏ giao diện thành các khối `.sao` độc lập, chạy đồng nhất giữa SSR, hydrate trình duyệt và app native.

## Tạo một component

Đặt tệp component trong `resources/saola/<context>/views/components/`. Khai báo đầu vào bằng `@props` ở đầu tệp:

```sao
@props {
    title: string = '',
    subtitle: string = '',
    active: boolean = false
}

<template>
    <div @class({ 'card': true, 'card-active': active })>
        <h3 class="card-title">{{ title }}</h3>
        <p #if="subtitle" class="card-sub">{{ subtitle }}</p>
        <div class="card-body">
            @slot
        </div>
    </div>
</template>
```

## Sử dụng component

Nạp component ở đầu view gọi bằng `@use`, sau đó gọi như thẻ PascalCase:

```sao
@use __component__ + 'card' as Card

<template>
    <Card title="Saola Kit" subtitle="Backend Rust" :active="true">
        <p>Context rõ ràng và route có tên.</p>
    </Card>
</template>
```

Dùng `:prop="expr"` cho biểu thức động (boolean, số, object, biến) và `prop="chuỗi"` cho chuỗi tĩnh.

## Phát sự kiện về view cha

Trong component con, gọi `$view.emit('tên_sự_kiện', dữ_liệu)` và lắng nghe ở view cha qua `@tên_sự_kiện(...)`:

```sao
{{-- Component con --}}
<button type="button" @click($view.emit('pick', item.id))>{{ item.label }}</button>
```

```sao
{{-- View cha --}}
<FilterChip :item="tag" @pick(onPickTag($event)) />
```

## Viết CSS component tương thích native

Khi hướng tới SwiftUI và Jetpack Compose cùng lúc với Web:

- Selector CSS của component chỉ khớp phần tử trong chính component đó — tránh viết `.cha .con` xuyên qua ranh giới component.
- Ưu tiên `display: flex` và `grid-template-columns: repeat(N, minmax(0, 1fr))` thay vì `position: absolute` hoặc `flex-wrap`.
- Quản lý trạng thái tương tác bằng state/props (`@class({ 'active': isOpen })`) thay vì phụ thuộc hoàn toàn vào `:hover`.

### Bước tiếp theo

Khám phá bộ thành phần giao diện đa nền tảng tích hợp sẵn trong [Saola UI](saola-ui).
