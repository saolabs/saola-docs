---
title: Trình soạn thảo & Trình biên dịch
description: Extension VS Code cho tệp .sao và các lệnh rust-saoc để xem mã sinh ra và kiểm tra cảnh báo.
---

# Trình soạn thảo & trình biên dịch

## VS Code

Extension **Saola for VS Code** (`saolabs.saola-language-support`) tô màu cú pháp, format, snippet, gợi ý chỉ thị và cảnh báo lỗi khai báo cho tệp `.sao`. Nếu chưa tìm thấy trong mục Extensions, đóng gói từ mã nguồn:

```bash
git clone https://github.com/saolabs/saola-language-support.git
cd saola-language-support && npm ci && npm run build && npx @vscode/vsce package
```

Rồi trong VS Code chọn **Extensions: Install from VSIX...**.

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
