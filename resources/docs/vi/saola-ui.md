---
title: Saola UI
description: Thư viện giao diện đa nền tảng. Mỗi component có một đặc tả JSON, được web, SwiftUI và Jetpack Compose vẽ.
---

# Saola UI

`saola-ui` là thư viện thành phần giao diện chính thức của hệ sinh thái Saola (`@use saolaui::...`). Mỗi thành phần có một đặc tả JSON duy nhất và được vẽ bằng bộ giao diện của chính nền tảng:

- **Web**: `.sao` + CSS (`sao/`)
- **Apple (iOS & macOS)**: SwiftUI (`SaolaUI`)
- **Android**: Jetpack Compose (`dev.saola.ui`)
- **Linux & Windows**: widget Rust đã có trong crate (feature `desktop`) nhưng view `.sao` chưa dùng được. Hãy phát hành bằng Tauri: xem [Desktop](desktop)

## Khi nào cần (và không cần) `saola-ui`?

- **Chỉ làm Web (SSR + SPA) hoặc đóng gói Tauri / Electron**: `saola-ui` là **tùy chọn**. Bạn hoàn toàn có thể viết `.sao` bằng HTML/CSS thuần, Tailwind CSS hoặc bất kỳ hệ thống style web nào. Chỉ cài `saola-ui` nếu bạn muốn dùng các thành phần thích ứng có sẵn hoặc dự định mở rộng sang Native thuần.
- **Làm app Native thuần (SwiftUI, Jetpack Compose)**: **Cần cài `saola-ui`** để các view `.sao` ánh xạ nhất quán sang widget native trên từng hệ điều hành.

## Tích hợp vào dự án

Thêm `saola-ui` vào `Cargo.toml` (hoặc chạy `cargo add saola-ui`):

```toml
[dependencies]
saola-ui = "0.4"
```

Khi chạy `saola build`, `saola-kit` tự phát hiện mọi crate có `[package.metadata.saola] ui = "saolaui"`, ghi vào `storage/saola/ui-libraries.json`, rồi tự động nối CSS, gói Swift và module Gradle Android.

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
- **Bề ngang < 900px**: `Scaffold` hiện `topBar` + `bottomBar`, đồng thời chuyển `sidebar` thành drawer trượt ngang (khi `drawerOpen` bật, `bottomBar` tự ẩn gọn).
- **`surface="neutral"` và prop `colors`**: Giữ nền trắng hoặc xám trung tính, màu `seed` chỉ dùng cho nút chính, mục đang chọn và đường nhấn. Từ `saola-ui` 0.3.16, truyền thêm `colors` (`surface`, `sidebar`, `rail`, kèm `dark`) để đặt màu riêng cho từng vùng nền của dự án.
- **Kính lỏng hệ thống trên iOS 26+**: Với `saola-ui` 0.4+ và `saola-native` 0.4.16+, `NavBar` + `NavItem` tự nối vào `UITabBarController` gốc của `SaolaRoot` để chạy hiệu ứng giọt nước kính lỏng (Liquid Glass) của iOS khi chạm, kéo trượt và chuyển màn; đồng thời `IconButton`, `Fab` và `Button` hỗ trợ `variant="glass"` dùng `.glassEffect(...)` bản địa.

## Mẫu bộ chọn ngôn ngữ

Luôn dựng bộ chọn ngôn ngữ bằng `Menu` có `caret="true"` và `MenuItem` (trên web `Menu` tự cuộn khi danh sách dài hơn màn hình, nhấn `Escape` để đóng và trả focus về nút mở):

```sao
<Menu :label="seo.language" caret="true">
    <MenuItem #foreach="seo.alternates as alt" #key="alt.locale" :label="alt.name" :href="alt.url" :selected="alt.current" />
</Menu>
```

## Tìm một thành phần

- [Danh mục component](ui-components) liệt kê mọi thành phần theo nhóm.
- Mục **Saola UI** của trang này cho xem trực tiếp từng thành phần, kèm prop, sự kiện và slot.
- `COMPONENTS.md` trong crate `saola-ui` có cùng các bảng đó cho trình soạn thảo hoặc trợ lý AI.
