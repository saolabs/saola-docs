---
title: Runtime Mail & SMTP
description: Dynamic SMTP mail delivery (use_runtime_mailer, MailMode, set_mail_mode_provider, SmtpTls) reconfigurable at runtime without restarting.
---

# Runtime Mail & SMTP

`saola_kit::smtp` replaces static `.env`-only mailers with a runtime-configurable mailer (`RUNTIME_MAILER = "saola"`). Admin dashboards or multi-process queue workers can update SMTP host, TLS mode, credentials, and `From` sender dynamically without restarting the server.

## 1. Enable the runtime mailer in `src/app.rs`

Call `use_runtime_mailer(config, env)` inside `.with_config(...)`:

```rust
use saola_kit::smtp::use_runtime_mailer;

Application::configure()
    .with_config(|config, env| {
        use_runtime_mailer(config, env);
    })
```

`.env` (`MAIL_MAILER`, `MAIL_HOST`, `MAIL_PORT`, `MAIL_USERNAME`, `MAIL_PASSWORD`) remains the safe default when using `MailMode::Env`.

## 2. Switching delivery mode dynamically

### Static runtime mode (`set_mail_mode`)

Update the active `MailMode` at any time:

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

### Database-backed provider (`set_mail_mode_provider`)

For multi-process web servers and background queue workers reading settings from a database:

```rust
use saola_kit::smtp::{MailMode, set_mail_mode_provider};

set_mail_mode_provider(|| async {
    load_mail_settings_from_db().await.unwrap_or(MailMode::Env)
});
```

Whenever `set_mail_mode_provider` is registered, it runs right before every outgoing message so admin changes take effect across every worker immediately.

## 3. `MailMode` and `SmtpTls` options

| Mode / TLS | Behavior |
|---|---|
| `MailMode::Env` | Follows `.env` (`MAIL_MAILER=smtp` uses `MAIL_*`, otherwise writes emails to log) |
| `MailMode::Log` | Logs the full rendered email without sending over network |
| `MailMode::Smtp(SmtpSettings)` | Sends directly via configured host, port, credentials, and `from` override |
| `SmtpTls::Implicit` | TLS from first byte (`smtps`, default port `465`) |
| `SmtpTls::StartTls` | Plain connection upgraded via `STARTTLS` (`587`) |
| `SmtpTls::None` | Unencrypted — rejected unless connecting to a loopback host without credentials |

### Next steps

Learn how CLI build and config presets tie your backend together in [CLI Reference](cli-reference).
