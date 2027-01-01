---
title: Mail & SMTP động
description: Cấu hình gửi mail SMTP cập nhật nóng khi đang chạy (use_runtime_mailer, MailMode, set_mail_mode_provider, SmtpTls) không cần khởi động lại server.
---

# Mail & SMTP động

`saola_kit::smtp` cho phép đổi máy chủ SMTP, chế độ mã hóa TLS, tài khoản xác thực và người gửi `From` ngay trong trang quản trị lúc hệ thống đang chạy (`RUNTIME_MAILER = "saola"`), áp dụng tức thì cho cả web server lẫn queue worker.

## 1. Bật runtime mailer trong `src/app.rs`

Thêm feature `smtp` bằng `cargo add saola-kit --features smtp`, rồi gọi `use_runtime_mailer(config, env)` bên trong `.with_config(...)`:

```rust
use saola_kit::smtp::use_runtime_mailer;

Application::configure()
    .with_config(|config, env| {
        use_runtime_mailer(config, env);
    })
```

Các biến trong `.env` (`MAIL_MAILER`, `MAIL_HOST`, `MAIL_PORT`, `MAIL_USERNAME`, `MAIL_PASSWORD` và `MAIL_SCHEME`: `smtp`, `smtps` hoặc `none`) vẫn được giữ làm giá trị dự phòng khi chế độ hiện tại là `MailMode::Env`.

## 2. Đổi chế độ gửi mail lúc chạy

### Gán trực tiếp (`set_mail_mode`)

```rust
use saola_kit::smtp::{MailMode, SmtpSettings, SmtpTls, set_mail_mode};

set_mail_mode(MailMode::Smtp(SmtpSettings {
    host: "smtp.example.com".into(),
    port: Some(587),
    tls: SmtpTls::StartTls,
    username: Some("postmaster@example.com".into()),
    password: Some("app-secret".into()),
    from: Some(("noreply@example.com".into(), "Saola App".into())),
}));
```

### Đọc động từ Database (`set_mail_mode_provider`)

Dành cho hệ thống chạy nhiều process (web server và background queue worker cùng đọc cấu hình từ DB):

```rust
use saola_kit::smtp::{MailMode, set_mail_mode_provider};

set_mail_mode_provider(|| async {
    load_mail_settings_from_db().await.unwrap_or(MailMode::Env)
});
```

Mỗi lần chuẩn bị gửi thư, hệ thống hỏi lại provider để cập nhật cấu hình mới nhất ngay lập tức. Từ lúc đó `set_mail_mode` không còn tác dụng.

## 3. Các tùy chọn `MailMode` và `SmtpTls`

| Tùy chọn | Hành vi |
|---|---|
| `MailMode::Env` | Theo `.env` (`MAIL_MAILER=smtp` dùng `MAIL_*`; giá trị khác thì như `MailMode::Log`) |
| `MailMode::Log` | Không gửi; chỉ ghi tiêu đề và số người nhận vào log |
| `MailMode::Smtp(SmtpSettings)` | Gửi qua SMTP với host, cổng, xác thực và địa chỉ `From` chỉ định |
| `SmtpTls::Implicit` | Mã hóa TLS ngay từ byte đầu (`smtps`, thường cổng `465`) |
| `SmtpTls::StartTls` | Kết nối thường rồi nâng cấp `STARTTLS` (thường cổng `587`) |
| `SmtpTls::None` | Không mã hóa — hệ thống từ chối trừ khi chạy loopback không kèm mật khẩu |
