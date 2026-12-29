---
title: Làm việc với AI coding agent
description: Cài bộ hướng dẫn và skill Saola bằng saola agents, rồi thiết lập Claude Code, Codex, Cursor và các agent khác để viết đúng quy ước.
---

# Làm việc với AI coding agent

`saola-kit` mang theo bộ hướng dẫn kiến trúc và các **skill** (quy trình đóng gói sẵn) cho agent viết mã. Cài vào dự án một lần, agent sẽ viết `.sao`, route và cấu hình theo đúng quy ước của Saola thay vì đoán theo Laravel PHP hay React.

## Cài bộ hướng dẫn

Sau khi đã thêm `saola-kit` và đăng ký `SaolaServiceProvider` (xem [Cài đặt](installation)), chạy tại thư mục chứa `Cargo.toml`:

```bash
saola agents
```

Lệnh này làm ba việc:

| Tạo ra | Nội dung |
|---|---|
| `.agents/saola/*.md` | Hướng dẫn trung lập với mọi agent: kiến trúc, context và trình bày, URL và xác thực, lập kế hoạch, cấu hình đa nền tảng, bố cục dự án, script, saola-ui, app native, phát hành |
| `.claude/skills/saola-*/SKILL.md` | Skill cho Claude Code, mỗi skill trỏ về một hướng dẫn ở trên |
| Một dòng trong `AGENTS.md` | Yêu cầu agent đọc `.agents/saola/README.md` (tạo `AGENTS.md` nếu chưa có) |

Commit cả ba để người mới và agent của họ dùng chung. Chạy lại lệnh khi tệp chưa đổi thì không có gì xảy ra. Khi nâng `saola-kit` mà một tệp hướng dẫn khác bản đi kèm, lệnh dừng và báo `differs. Move it aside and rerun`: đổi tên tệp cũ, chạy lại, rồi so hai bản. Quyết định riêng của dự án nên để trong tài liệu của dự án, không sửa trực tiếp `.agents/saola/`.

## Skill của Laravel for Rust

Dự án tạo bằng `laravel new <tên> --rust` đã có sẵn `.agents/skills/` (models và database, validation, auth, queue, kiểm thử, nâng cấp...), `AGENTS.md` và `CLAUDE.md`. Đó là phần framework; skill `saola-*` bổ sung phần Saola.

## Thiết lập theo từng agent

### Claude Code

Skill nằm ở `.claude/skills/` nên được tự nhận. Gõ `/saola-plan` để gọi trực tiếp, hoặc cứ mô tả yêu cầu: agent chọn skill theo phần `description`. `CLAUDE.md` của skeleton chỉ có dòng `@AGENTS.md` để nạp hướng dẫn chung; dự án cũ chưa có thì thêm tệp đó:

```bash
echo '@AGENTS.md' > CLAUDE.md
```

### Codex

Codex đọc `AGENTS.md`, nên đã đi tới `.agents/saola/`. Skill theo dự án của Codex lại nằm ở `.agents/skills/`, còn `saola agents` ghi vào `.claude/skills/`. Muốn gọi `$saola-plan`, chép sang:

```bash
mkdir -p .agents/skills && cp -R .claude/skills/saola-* .agents/skills/
```

### Cursor

Cursor đọc `AGENTS.md` và, để tương thích, cả `.claude/skills/`. Trong khung Agent gõ `/` rồi tìm tên skill. Nếu phiên bản của bạn không thấy, chép vào `.agents/skills/` như phần Codex.

### Agent khác

Agent nào đọc được tệp trong repo đều dùng được. Nếu nó không đọc `AGENTS.md`, hãy nói ngay câu đầu:

```text
Đọc AGENTS.md và .agents/saola/README.md, rồi làm theo trước khi viết mã.
```

Cách các công cụ tìm skill thay đổi theo phiên bản; khi khác mô tả ở đây, xem tài liệu của công cụ đó.

## Giao việc cho agent hiệu quả

- Nói rõ context và nền tảng: "thêm trang đơn hàng cho context `admin`, chỉ web".
- Yêu cầu agent tự kiểm: `saola check`, `cargo test`, `saola build web`, `saola config:show`.
- Không cho sửa mã sinh ra: `platforms/*/generated/`, `public/build/`, `resources/js/saola/`, `resources/views/<context>/`.
- Với giao diện, yêu cầu tra `COMPONENTS.md` của saola-ui thay vì đoán tên prop.

## Không dùng agent

Mọi việc skill làm đều là lệnh CLI bình thường. Theo [Hướng dẫn từng bước](tutorial) và [Tham chiếu CLI](cli-reference).
