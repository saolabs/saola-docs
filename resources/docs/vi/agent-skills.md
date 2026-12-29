---
title: Các skill Saola
description: saola-plan, saola-name, saola-config, saola-urls-and-auth, saola-script, saola-ui và saola-native, khi nào dùng, cách gọi và kết quả trả về.
---

# Các skill Saola

Mỗi skill là một tệp `SKILL.md` ngắn: phần `description` cho agent biết khi nào dùng, phần thân trỏ tới hướng dẫn đầy đủ trong `.agents/saola/`. Cài bằng `saola agents` (xem [Làm việc với AI coding agent](ai-agents)).

| Skill | Dùng khi | Kết quả |
|---|---|---|
| `saola-plan` | Bắt đầu, mở rộng hoặc thiết kế lại ứng dụng | `docs/DESIGN_<slug>_<ngày>.md` đã được bạn duyệt, danh sách thư viện cần cài |
| `saola-name` | Chưa có tên hoặc phân vân về tên | 3–5 tên đã kiểm registry và tên miền; slug, bundle id |
| `saola-config` | Thêm context, nền tảng hoặc app (người dùng, quản trị) | `sao.config.json` sinh bằng CLI và đã kiểm bằng `saola config:show` |
| `saola-urls-and-auth` | Viết link, form, gọi API, route, đăng nhập | Mã chỉ dùng `href()`, route có tên, đúng chế độ cookie/Bearer |
| `saola-script` | Viết script của view hoặc module `.ts` dùng chung, hoặc sửa lỗi do `saola check` báo | Mã có kiểu, biên dịch được cho mọi nền tảng |
| `saola-ui` | Dựng hoặc sửa màn hình | Dùng đúng component và prop của saola-ui |
| `saola-native` | Sửa view/script/CSS chạy trên iOS, Android, desktop native; ký và phát hành | Không sửa `generated/`, web không đổi hành vi |

> `saola-kit` 0.9 cài đủ bảy skill. Bản cũ hơn có ít hơn: nâng cấp rồi chạy lại `saola agents`.

## `saola-plan`: từ ý tưởng tới bản thiết kế

```text
/saola-plan Tôi muốn làm app đặt lịch cho phòng khám nhỏ, có web cho bệnh nhân và app cho lễ tân.
```

Agent đọc dự án, phỏng vấn theo từng đợt (tên và người dùng, nền tảng, dữ liệu, luồng chính, đăng nhập, chất lượng), tóm tắt để bạn xác nhận, rồi viết tài liệu thiết kế. Nó **không viết mã hay cài thư viện trước khi bạn duyệt**. Khi quyết định đổi, tài liệu được sửa trước, mã sửa sau.

## `saola-name`: chọn tên

```text
/saola-name App ghi chú công việc cho đội bán hàng, tên đọc được bằng tiếng Việt.
```

Agent đề xuất nhiều hướng tên, kiểm bằng lệnh thật (`cargo search`, `npm view`, `dig`, `gh`), đưa danh sách ngắn kèm khuyến nghị. Bạn là người chọn. Tra cứu nhãn hiệu pháp lý vẫn là việc của bạn.

## `saola-config`: cấu hình đa nền tảng

```text
/saola-config Thêm app quản trị riêng, desktop dùng Tauri.
```

Agent dùng `saola config:init`, `saola context:add`, `saola app:add`, `saola app:target` rồi xác nhận bằng `saola config:show`. Chi tiết ở [Cấu hình sao.config.json](configuration).

## `saola-urls-and-auth`: route và xác thực

```text
/saola-urls-and-auth Rà các view trong resources/saola/web, sửa chỗ viết cứng đường dẫn.
```

Quy tắc ở [URL & Route](url-and-routes) và [Xác thực](auth).

## `saola-script`, `saola-ui` và `saola-native`

```text
Dùng skill saola-script: chạy saola check và sửa hết lỗi trong resources/saola/app.
```

```text
Dùng skill saola-ui: dựng màn hình danh sách đơn hàng có tìm kiếm, phân trang và trạng thái rỗng.
```

```text
Dùng skill saola-native: build main:android, gom cảnh báo compiler và sửa nhóm lớn nhất.
```

## Viết skill cho dự án của bạn

Tạo `.claude/skills/<tên>/SKILL.md` (Codex: `.agents/skills/<tên>/SKILL.md`):

```text
---
name: release-checklist
description: Use before releasing this app to production.
---

1. Run cargo test.
2. Run saola build web.
3. Follow docs/RELEASE.md.
```

`description` quyết định agent có tự gọi skill hay không, nên hãy viết đúng tình huống sử dụng.
