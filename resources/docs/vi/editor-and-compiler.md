---
title: Trình soạn thảo & Trình biên dịch
description: Extension VS Code cho tệp .sao và các lệnh rust-saoc để xem mã sinh ra và kiểm tra cảnh báo.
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

## `rust-saoc`

`saola:build` gọi trình biên dịch này giúp bạn. Chạy tay khi cần xem mã sinh ra hoặc cảnh báo.

```bash
cargo install saola-compiler
rust-saoc --version
```

| Lệnh | Kết quả |
|---|---|
| `rust-saoc view-file page.sao` | Lớp view JavaScript cho client |
| `rust-saoc view-ssr page.sao` | Template MiniJinja cho SSR |
| `rust-saoc compile page.sao --json --strict-urls` | JSON gồm mã và `warnings`; từ chối đường dẫn viết cứng |
| `rust-saoc native-build <views> --out=<dir> ...` | Mã SwiftUI, Compose hoặc desktop; `saola:build` truyền sẵn tham số |

`rust-saoc --version` phải in ra số phiên bản. Bản cũ không in được thì cài đè bằng `cargo install saola-compiler --force`.
