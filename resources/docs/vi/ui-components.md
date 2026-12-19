---
title: Danh mục 77 Component Saola UI & Thư viện tùy chỉnh
description: Bảng tra cứu đầy đủ 77 thành phần saola-ui đồng bộ trên Web, SwiftUI, Jetpack Compose và Rust Desktop, cùng cách đóng gói thư viện UI riêng.
---

# Danh mục 77 Component Saola UI & Thư viện tùy chỉnh

`saola-ui` định nghĩa **77 component** từ một đặc tả JSON duy nhất và đồng bộ qua bốn đích: Web (`.sao`), iOS/macOS (`SaolaUI` Swift), Android (`dev.saola.ui` Compose) và Desktop Rust (`saola-ui::desktop`).

## Cách nạp component

Nạp nhiều component từ gốc hoặc chỉ định rõ nhóm con:

```sao
@use saolaui::{ Theme, Scaffold, TopAppBar, NavBar, NavItem, Button, Card }
@use saolaui::inputs::TextField
@use saolaui::overlays::{ Menu, MenuItem, Modal }
```

## Đầy đủ 77 component theo nhóm

| Nhóm | Số lượng | Các component |
|---|---|---|
| Foundation | 8 | `Theme`, `Surface`, `Text`, `Strong`, `Em`, `Icon`, `Image`, `Avatar` |
| Layout | 13 | `Scaffold`, `ScrollView`, `Box`, `Row`, `Stack`, `Grid`, `Card`, `Accordion`, `Carousel`, `Divider`, `Spacer`, `Hero`, `Footer` |
| Actions | 5 | `Button`, `IconButton`, `Fab`, `Chip`, `Link` |
| Inputs | 11 | `TextField`, `SearchField`, `Checkbox`, `Radio`, `Switch`, `Slider`, `Select`, `SelectOption`, `Segment`, `SegmentItem`, `DatePicker` |
| Navigation | 10 | `TopAppBar`, `NavBar`, `NavRail`, `NavItem`, `Shortcut`, `Breadcrumbs`, `Breadcrumb`, `Tabs`, `TabItem`, `Pagination` |
| Data | 15 | `ListItem`, `SectionHeader`, `Badge`, `Cover`, `Rating`, `ReorderList`, `ReorderItem`, `SwipeItem`, `SwipeAction`, `Stat`, `MediaCard`, `MiniPlayer`, `Table`, `TableRow`, `TableCell` |
| Feedback | 5 | `Spinner`, `ProgressBar`, `Skeleton`, `Banner`, `EmptyState` |
| Overlays | 6 | `Menu`, `MenuItem`, `Modal`, `Alert`, `Toast`, `Loading` |
| Chat | 4 | `Message`, `Composer`, `CodeBlock`, `TypingIndicator` |

## Thuộc tính bố cục dùng chung (`SUILayoutProps`)

Các component bật `"layoutProps": true` nhận trực tiếp thuộc tính bố cục đa nền tảng:

```sao
<Row gap="md" pad="sm">
    <TextField label="Tiêu đề" :value="title" @input(setTitle($event)) fill="true" />
    <Button label="Lưu" variant="solid" @click(save()) />
</Row>
```

Các token khoảng cách chuẩn (`xs` → `4`, `sm` → `8`, `md` → `16`, `lg` → `24`) và `fill="true"` (`flex: 1` / `.frame(maxWidth: .infinity)` / `Modifier.weight(1f)`) hoạt động đồng bộ trên mọi đích.

## Tạo hoặc đổi tên bí danh thư viện UI riêng

Bất kỳ crate Rust nào đều có thể phát hành bộ component `.sao` bằng mục `[package.metadata.saola]` trong `Cargo.toml`:

```toml
[package.metadata.saola]
ui = "acme"
resources = "resources"
```

1. `saola-kit` tự đọc metadata vào `storage/saola/ui-libraries.json` (`SAOLA_UI_LIBS`), tự gắn nguồn Swift, module Kotlin và font đi kèm khi build.
2. Đổi tiền tố gọi trong `sao.config.json`:

   ```json
   {
     "ui": {
       "kit": "saola-ui"
     }
   }
   ```

   Khi đó view có thể viết `@use kit::actions::Button` thay cho `saolaui`.

### Bước tiếp theo

Xem bộ quy tắc giao diện bắt buộc tại [Quy tắc Thiết kế](design-rules) hoặc kỹ thuật mở rộng native tại [Cầu nối Native & CSS](native-bridges).
