---
title: Trình soạn thảo & Trình biên dịch
description: Extension VS Code cho tệp .sao, lệnh saola check và saola compile, và cách xem mã sinh ra.
---

# Trình soạn thảo & trình biên dịch

## VS Code

Extension chính thức **[Saola for VS Code](https://marketplace.visualstudio.com/items?itemName=saolabs.saola-language-support)** (`saolabs.saola-language-support`) đã có mặt trên Visual Studio Code Marketplace, hỗ trợ tô màu cú pháp, format, snippet, gợi ý chỉ thị, điều hướng và cảnh báo lỗi khai báo cho tệp `.sao`.

Cài đặt trực tiếp trong VS Code Extensions hoặc bằng CLI:

```bash
code --install-extension saolabs.saola-language-support
```

Hoặc mở trang chính thức tại [Visual Studio Code Marketplace](https://marketplace.visualstudio.com/items?itemName=saolabs.saola-language-support).

```json
"[saola]": {
    "editor.defaultFormatter": "saolabs.saola-language-support",
    "editor.formatOnSave": true
}
```

## Kiểm tra và biên dịch

Mọi việc hằng ngày đều nằm trong lệnh `saola`:

| Lệnh | Việc làm |
|---|---|
| `saola check` | Tìm lỗi cú pháp, chỗ đụng DOM và lỗi kiểu trong tệp `.sao` và `.ts` |
| `saola compile` | Biên dịch view cho web; `--watch` để chạy liên tục, `--check` chỉ báo đầu ra đã cũ |
| `saola build <đích>` | Biên dịch và build một nền tảng |
| `saola --version` | In phiên bản builder và trình biên dịch đang dùng |

## Xem mã sinh ra

`saola` tự gọi trình biên dịch `rust-saoc`. Chỉ cần gọi tay khi muốn đọc một view được dịch thành gì.

```bash
cargo install saola-compiler
rust-saoc --version
```

| Lệnh | Kết quả |
|---|---|
| `rust-saoc view-file page.sao` | Lớp view JavaScript cho client |
| `rust-saoc view-ssr page.sao` | Template MiniJinja cho SSR |
| `rust-saoc compile page.sao --json --strict-urls` | JSON gồm mã và `warnings`; từ chối đường dẫn viết cứng |
| `rust-saoc native-build <views> --out=<dir> ...` | Mã SwiftUI, Compose hoặc desktop; `saola build` truyền sẵn tham số |

`rust-saoc --version` phải in ra số phiên bản. Bản cũ không in được thì cài đè bằng `cargo install saola-compiler --force`.
