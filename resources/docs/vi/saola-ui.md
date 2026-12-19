---
title: Saola UI
description: Thư viện giao diện đa nền tảng từ một đặc tả JSON cho bốn đích: Web, SwiftUI, Jetpack Compose và Rust desktop.
---

# Saola UI

`saola-ui` là thư viện thành phần giao diện chính thức của hệ sinh thái Saola (`@use saolaui::...`). Mỗi thành phần xuất phát từ một đặc tả JSON duy nhất và được cài đặt đồng bộ trên bốn đích:

- **Web**: `.sao` + CSS (`resources/sao/`)
- **Apple (iOS & macOS)**: SwiftUI (`SaolaUI`)
- **Android**: Jetpack Compose (`dev.saola.ui`)
- **Linux & Windows**: Rust desktop (`saola-ui` feature `desktop` trên `saola-native`)

## Tích hợp vào dự án

Thêm `saola-ui` vào `Cargo.toml`:

```toml
[dependencies]
saola-ui = "0.1"
```

Khi chạy `saola:build`, `saola-kit` tự phát hiện mọi crate có `[package.metadata.saola] ui = "saolaui"`, ghi vào `storage/saola/ui-libraries.json`, rồi tự động nối CSS, gói Swift và module Gradle Android.

## Khung thích ứng (`Theme` và `Scaffold`)

Mỗi context chỉ dùng một layout `Scaffold` cho cả web lẫn di động:

```sao
@use saolaui::{ Theme, Scaffold, TopAppBar, NavBar, NavItem, ScrollView, Menu, MenuItem, IconButton }

@state drawerOpen: boolean = false

<template>
    <Theme seed="#e5482a" mode="system" surface="neutral">
        <Scaffold drawerOnly="true" :drawerOpen="drawerOpen" @drawerClose(setDrawerOpen(false))>
            <ScrollView #slot="sidebar" fill="true">
                @useBlock('drawer')
            </ScrollView>
            <header #slot="header" class="topbar">...</header>
            <TopAppBar #slot="topBar" title="Ứng dụng">
                <IconButton #slot="leading" icon="menu" label="Menu" @click(setDrawerOpen(true)) />
            </TopAppBar>
            <NavBar #slot="bottomBar">
                <NavItem icon="home" label="Trang chủ" :active="true" to="home" />
            </NavBar>
            <ScrollView fill="true">
                @useBlock('content')
            </ScrollView>
        </Scaffold>
    </Theme>
</template>
```

- **Bề ngang >= 900px**: `Scaffold` hiện `header` (hoặc `rail` cho app làm việc) và ẩn `topBar`/`bottomBar`.
- **Bề ngang < 900px**: `Scaffold` hiện `topBar` + `bottomBar`, đồng thời biến `sidebar` thành ngăn kéo trượt ngang.
- **`surface="neutral"`**: Giữ nền trắng hoặc xám trung tính, màu `seed` chỉ dùng cho nút chính, mục đang chọn và đường nhấn.

## Mẫu bộ chọn ngôn ngữ

Luôn dựng bộ chọn ngôn ngữ bằng `Menu` có `caret="true"` và `MenuItem`:

```sao
<Menu :label="seo.language" caret="true">
    <MenuItem #foreach="seo.alternates as alt" #key="alt.locale" :label="alt.name" :href="alt.url" :selected="alt.current" />
</Menu>
```

## Các nhóm thành phần

| Nhóm | Thành phần |
|---|---|
| Nền tảng (Foundation) | `Theme`, `Surface`, `Text`, `Strong`, `Em`, `Icon`, `Image`, `Divider`, `Spacer`, `Box` |
| Bố cục (Layout) | `Scaffold`, `ScrollView`, `Row`, `Stack`, `Grid`, `SectionHeader` |
| Điều hướng (Navigation) | `TopAppBar`, `NavBar`, `NavRail`, `NavItem`, `Shortcut`, `Breadcrumbs`, `Breadcrumb`, `Tabs`, `TabItem`, `Pagination`, `Link` |
| Hành động & Nhập liệu | `Button`, `IconButton`, `Fab`, `TextField`, `SearchField`, `Select`, `Checkbox`, `Radio`, `Switch`, `Slider`, `DatePicker`, `Composer` |
| Lớp phủ & Phản hồi | `Menu`, `MenuItem`, `Modal`, `Alert`, `Toast`, `Badge`, `Spinner`, `ProgressBar`, `Skeleton`, `Banner`, `EmptyState`, `Stat` |

Bảng props, sự kiện và slot của cả 77 thành phần nằm ở `resources/COMPONENTS.md` trong `saola-ui` (sinh từ đặc tả).

### Bước tiếp theo

Tìm hiểu cơ chế định tuyến bằng tên route trong [Router](router).
