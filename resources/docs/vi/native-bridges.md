---
title: Native Bridges, SaolaValue & Quy tắc CSS
description: Mở rộng tính năng hệ điều hành cho SwiftUI/Compose qua .native.ts, .native.sao, declare function Swift/Kotlin, data-native-* và chuẩn CSS native.
---

# Native Bridges, `SaolaValue` & Quy tắc CSS

Trên iOS, macOS và Android, view `.sao` trở thành mã SwiftUI và Jetpack Compose, không dùng WebView. Trang này nói về mã riêng cho một nền tảng, dạng dữ liệu mà Swift và Kotlin của bạn nhận được, và phần CSS chạy được ở mọi nơi.

## 1. Ghi đè riêng cho Native mà không đổi hành vi Web

| Cơ chế | Công dụng | Quy tắc |
|---|---|---|
| `<tên>.native.ts` + `<tên>.ts` | Thay module dùng API DOM (`document`, `window`) hoặc gói npm web bằng mã tương thích native | Giữ nguyên chữ ký hàm export |
| `<tên>.native.sao` + `<tên>.sao` | Thay riêng thành phần HTML/SVG phức tạp (vd code block tô màu cú pháp trên web vs `<pre>` gọn trên native) | Chỉ dùng cho **component**; không tách `layout.native.sao` vì `Scaffold` tự thích ứng |
| `<tên>.android.sao` | Màn hình chỉ cho Android; thay cả hai tệp trên | Là màn thứ hai phải giữ cho khớp: chỉ dùng khi màn chung không lên được Android |
| Khối theo nền tảng: `<ios>`, `@only('ios', 'android')`, `<script ios setup>` | Khác nhau vài dòng giữa các nền tảng trong cùng một view | Xem mục bên dưới |
| Thuộc tính `data-native-*` | Thiết lập chỉ app đọc, đặt trong view dùng chung | Xem bảng bên dưới |
| `@media (saola-native) { … }` | CSS chỉ cho app: trình duyệt bỏ qua | Đặt sau các quy tắc web, selector mạnh ít nhất bằng |
| `declare function` + `*.native.swift` / `*.native.kt` | Gọi trực tiếp API phần cứng hoặc SDK iOS/Android từ `<script setup>` | Compiler liên kết thẳng tới symbol Swift/Kotlin của bạn |

### Ví dụ cặp `native.sao` cho component

```text
views/components/
├── code-block.sao          # Web: render từng dòng span tô màu cú pháp
└── code-block.native.sao   # Native: render <pre>{{ text }}</pre> mượt nhẹ
```

Compiler tự chọn `.native.sao` khi chạy `native-build` trong khi bản Web vẫn dùng bản `.sao` bình thường.

### Thuộc tính chỉ app đọc

Trình duyệt bỏ qua chúng nên web không đổi gì:

| Thuộc tính | Trên iOS, macOS và Android |
|---|---|
| `data-native-model="draft"` trên phần tử `contenteditable` | Ô nhập nhiều dòng gắn với `@state draft: string`; `data-placeholder` là chữ gợi ý |
| `data-native-enter="submit"` trên ô nhiều dòng trong `<form @submit>` | Enter của bàn phím rời gửi form, Shift+Enter xuống dòng |
| `data-native-markdown` trên phần tử bọc `{!! md(text) !!}` | Vẽ nội dung Markdown. Ở đó `md` phải trả nguyên văn: dùng cặp `.native.ts` |
| `data-native-scroll="bottom"` trên khung cuộn | Luôn ở dòng cuối, như khung chat |
| `data-native-scroll-if="open"` | Chỉ cuộn khi biểu thức đúng |

### Phần riêng cho một nền tảng trong cùng một view

Cần `saola-compiler` 0.0.28 và `@saolabs/builder` 2.2. Có sáu tên, không phân biệt hoa thường: `web`, `ios`, `android`, `macos`, `linux`, `windows`. Phần không ghi tên nào thì dùng cho mọi nền tảng.

```sao
@only('macos', 'linux', 'windows')
@const columns: number = 3
@endonly
@only('web', 'ios', 'android')
@const columns: number = 1
@endonly

<script setup lang="ts">
// mọi nền tảng
</script>

<script ios android setup lang="ts">
// chỉ iOS và Android
</script>

<script setup="windows,linux" lang="ts">
// Windows và Linux, cách viết khác của <script windows linux setup>
</script>

<template>
    @only('ios', 'macos')
        <p>App Store</p>
    @endonly
    @androidonly
        <p>Google Play</p>
    @endandroidonly
    <web>
        <p>Thanh toán trên trang này</p>
    </web>
</template>

<style ios>
    p { font-weight: 600; }
</style>
```

- **`web` là trang chạy trong trình duyệt**, kể cả trên điện thoại. App đóng gói tính theo hệ điều hành của nó: app Tauri trên Windows là `windows`, không phải `web`. iPad là `ios`.
- Phần của nền tảng khác bị bỏ trước khi biên dịch, nên hai phần được trùng tên, như `columns` ở trên. Không có nhánh «còn lại»: viết `@only` với những tên còn lại.
- Nhiều `<script setup>` trong một view gộp làm một. Hàm mà phần chung gọi tới thì nền tảng nào cũng phải có; `saola check` báo tên nền tảng còn thiếu.
- `<script web setup>` được dùng DOM. Trong `<script>` không viết `@only`, hãy tách ra một thẻ `<script ios setup>`.
- Mở bằng gì thì đóng bằng nấy: `</ios>`, `@endiosonly`, `@endonly`. Viết sai thì mọi bản build đều báo lỗi kèm số dòng.
- Component không đặt tên `Web`, `Ios`, `Android`, `Macos`, `Linux`, `Windows`; đổi tên bằng `as`.

## 2. `SaolaValue` (dữ liệu động trên Swift & Kotlin)

Do dữ liệu trang và props `.sao` có cấu trúc động (`Record<string, any>`), `SaolaNative` ánh xạ qua kiểu `SaolaValue`:

- **Swift**: `@dynamicMemberLookup enum SaolaValue` (truy cập dấu chấm `page.title`, `seo.alternates`, giữ đúng thứ tự khóa JS, kèm helper `saolaText(...)`, `saolaTruthy(...)`, `saolaRows(...)`).
- **Kotlin**: `sealed class SaolaValue` (`orderedKeys()`, tích hợp Compose Snapshot qua `SaolaAppState`).

## 3. Checklist viết CSS an toàn cho cả Web & Native

`rust-saoc` dịch trực tiếp CSS sang SwiftUI modifier và Compose `Modifier`. Tuân thủ các quy tắc sau để bản build không phát sinh cảnh báo hay lệch hiển thị:

- **Không dùng `linear-gradient(...)` hoặc `backdrop-filter`** — dùng màu nền phẳng đồng nhất.
- **Không dùng `flex-wrap: wrap`** — dùng `display: flex; flex-direction: row|column` hoặc lưới cố định theo breakpoint.
- **Lưới CSS (`display: grid`)** — luôn khai báo dạng `grid-template-columns: repeat(N, minmax(0, 1fr))` theo từng `@media`.
- **`position: absolute`** — chạy khi cha trực tiếp có `position` và phần tử đặt `top`, `right`, `bottom` hoặc `left` bằng px. `position: fixed` phủ lên màn hình và cũng cần một mép. `transform: translate(...)` chỉ nhận px.
- **Cuộn** — `overflow-y: auto` cuộn được trên khối `flex: 1` trong cột, hoặc khối `height: 100%`.
- **Viền đồng nhất khi bo góc** — không trộn `border-top` / `border-left` đơn lẻ trên phần tử đang đặt `border-radius`.
- **Không dùng selector cha-con xuyên ranh giới component** — gắn class trực tiếp lên phần tử cần style trong cùng `.sao`.
- **Không viết class `sui-…` lên thẻ của bạn** — CSS đó chỉ có trên web. Hãy dùng component của `saola-ui`.
- **Liên kết nội tuyến (`<a>`)**: `<a href="...">` trong đoạn văn tự động dựng thành `saolaLinkText` bấm được trên SwiftUI; link ngoài hoặc khác context tự mở trong trình duyệt hệ điều hành.

## 4. Kiểm tra nhanh cảnh báo compiler không cần Xcode/Gradle

```bash
saola build main:ios --codegen-only 2> native.log
```

Mọi lỗi `UNSUPPORTED` hoặc sai lệch giao diện đều phải sửa ở compiler, runtime (`saola-native`) hoặc nguồn `.sao`/CSS — **tuyệt đối không** sửa tay vào `platforms/*/generated/`.
