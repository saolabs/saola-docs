---
title: Quy tắc thiết kế giao diện
description: Luật bắt buộc cho mọi giao diện Saola: bộ chọn ngôn ngữ dropdown, một layout Scaffold duy nhất và nền trung tính.
---

# Quy tắc thiết kế giao diện

Mọi giao diện Saola — Web (SSR + SPA), iOS, Android, macOS và desktop — tuân theo ba quy tắc bắt buộc để cùng một mã `.sao` hiển thị gọn đẹp trên mọi kích thước màn hình và nền tảng.

## 1. Bộ chọn ngôn ngữ: luôn là dropdown

1. **Cấm liệt kê từng ngôn ngữ ra giao diện** theo kiểu `EN | VI`, `English · Tiếng Việt`, hàng tab, chip hay cờ quốc gia — kể cả khi chỉ có hai ngôn ngữ.
2. **Chỉ một nút `Menu` có `caret="true"`** hiển thị **tên tự gọi** của ngôn ngữ đang dùng (`English`, `Tiếng Việt`).
3. **Mỗi `MenuItem` hiển thị tên tự gọi của ngôn ngữ đó** (`English`, `Tiếng Việt`, `日本語`), dẫn tới bản dịch của **chính trang đang xem**, và đánh dấu mục hiện tại bằng `:selected="alt.current"`.
4. **Tải lại trang khi đổi ngôn ngữ**: `MenuItem` có `:href` tự sinh `<a data-nav="false">` trên web để tải lại `__site` + từ điển mới, và tự gọi `SaolaRouter.restart()` trên app native.

```sao
@use saolaui::{ Menu, MenuItem }

<Menu :label="seo.language" caret="true">
    <MenuItem #foreach="seo.alternates as alt" #key="alt.locale" :label="alt.name" :href="alt.url" :selected="alt.current" />
</Menu>
```

## 2. Một layout thích ứng cho mỗi context (`Scaffold`)

- **Không tách `site.native.sao` riêng cho layout**. Mỗi context chỉ dùng một `site.sao` bọc trong `saolaui::Scaffold`.
- **Đổi bố cục theo bề ngang (`900px`)**, không kiểm tra nền tảng lúc chạy:
  - **Từ `900px` trở lên**: `Scaffold` hiện `#slot="header"` (cho website/tài liệu) hoặc `#slot="rail"` (cho app làm việc).
  - **Nhỏ hơn `900px`**: `Scaffold` hiện `#slot="topBar"` và `#slot="bottomBar"` (`NavBar`), đồng thời biến `#slot="sidebar"` thành ngăn kéo mở bằng nút `IconButton icon="menu"`.
- **Điều hướng phụ trên màn hẹp**: Đặt mục lục hoặc bộ lọc vào `@block('drawer')` và truyền `drawerOnly="true"` cho `Scaffold` khi bản desktop hiển thị cột điều hướng đó ngay trong thân trang.

## 3. Nền trung tính, chỉ nhấn bằng màu thương hiệu

Dùng nền trắng hoặc xám trung tính (`<Theme seed="#d93a11" mode="system" surface="neutral">`). Chỉ dùng màu thương hiệu cho nút chính, mục đang chọn và đường viền focus.

## 4. Thiếu khả năng thì bổ sung vào `saola-ui`

Khi một layout hoặc widget còn thiếu prop trên Web, SwiftUI hay Compose, hãy bổ sung vào đặc tả `saola-ui` và cả bốn đích thay vì vá tạm bằng CSS cục bộ hoặc nhân đôi file `.native.sao`.

### Bước tiếp theo

Tìm hiểu cơ chế định tuyến bằng tên route trong [Router](router).
