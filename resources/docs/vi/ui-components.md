---
title: Danh mục Component Saola UI & Thư viện tùy chỉnh
description: Mọi component saola-ui theo nhóm, các prop bố cục dùng chung, và cách đóng gói thư viện component của riêng bạn.
---

# Danh mục Component Saola UI & Thư viện tùy chỉnh

`saola-ui` có **80 component**. Mỗi component có một đặc tả JSON và ba bản cài đặt mà view dùng được: Web (`.sao`), iOS/macOS (`SaolaUI` bằng Swift) và Android (`dev.saola.ui` bằng Compose). Mục **Saola UI** của trang này cho xem trực tiếp, kèm đủ prop, sự kiện và slot.

## Cách nạp component

Nạp nhiều component từ gốc hoặc chỉ định rõ nhóm con:

```sao
@use saolaui::{ Theme, Scaffold, TopAppBar, NavBar, NavItem, Button, Card }
@use saolaui::inputs::TextField
@use saolaui::overlays::{ Menu, MenuItem, Modal }
```

## Đầy đủ 80 component

| Nhóm | Số lượng | Các component |
|---|---|---|
| Foundation | 9 | `Theme`, `Surface`, `Text`, `Strong`, `Em`, `Icon`, `Image`, `Avatar`, `WebView` |
| Layout | 14 | `Scaffold`, `ScrollView`, `Box`, `Row`, `Stack`, `Grid`, `Card`, `ListGroup`, `Accordion`, `Carousel`, `Divider`, `Spacer`, `Hero`, `Footer` |
| Actions | 5 | `Button`, `IconButton`, `Fab`, `Chip`, `Link` |
| Inputs | 11 | `TextField`, `SearchField`, `Checkbox`, `Radio`, `Switch`, `Slider`, `Select`, `SelectOption`, `Segment`, `SegmentItem`, `DatePicker` |
| Navigation | 10 | `TopAppBar`, `NavBar`, `NavRail`, `NavItem`, `Shortcut`, `Breadcrumbs`, `Breadcrumb`, `Tabs`, `TabItem`, `Pagination` |
| Data | 15 | `ListItem`, `SectionHeader`, `Badge`, `Cover`, `Rating`, `ReorderList`, `ReorderItem`, `SwipeItem`, `SwipeAction`, `Stat`, `MediaCard`, `MiniPlayer`, `Table`, `TableRow`, `TableCell` |
| Feedback | 6 | `Spinner`, `ProgressBar`, `ProgressRing`, `Skeleton`, `Banner`, `EmptyState` |
| Overlays | 6 | `Menu`, `MenuItem`, `Modal`, `Alert`, `Toast`, `Loading` |
| Chat | 4 | `Message`, `Composer`, `CodeBlock`, `TypingIndicator` |

## Prop bố cục dùng chung

Mọi component trừ `Theme`, `Strong` và `Em` còn nhận các prop bố cục, nên màn hình gần như không phải viết CSS riêng:

| Prop | Dùng để |
|---|---|
| `margin`, `marginX`, `marginY`, `marginTop`, `marginBottom`, `marginStart`, `marginEnd` | Khoảng trống quanh component |
| `width`, `height`, `minWidth`, `maxWidth`, `minHeight`, `maxHeight` | Kích thước |
| `fill`, `grow`, `shrink`, `alignSelf`, `span`, `order` | Vị trí trong `Row`, `Stack` hoặc `Grid` |
| `anchor`, `offset`, `hidden` | Ghim vào một mép, dời đi, hoặc không hiện |

```sao
<Row gap="md" padding="sm">
    <TextField label="Tiêu đề" :value="title" @input(setTitle($event)) fill="true" />
    <Button @click(save())>Lưu</Button>
</Row>
```

Khoảng cách lấy một nấc của cùng một thang: `none` (0), `xs` (4), `sm` (8), `md` (16), `lg` (24), `xl` (32), hoặc một số pixel như `gap="12"`. `fill="true"` chiếm hết chỗ còn lại.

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
