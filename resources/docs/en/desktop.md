---
title: Desktop
description: Package any Saola context into a Tauri (default), Electron, or native Rust desktop app with OS Keychain storage and CORS setup.
---

# Desktop

Saola packages any `.sao` context into a desktop app using **Tauri** (default), **Electron**, or **native Rust desktop** (`native`), reusing your stylesheets, router, and `App.*` services. With Tauri and Electron, **`saola-ui` is optional** if you already use HTML/CSS/Tailwind.

## 1. Configure desktop in `sao.config.json`

```json
{
  "apps": {
    "main": {
      "name": "Saola",
      "id": "org.saolabs.docs",
      "context": "web",
      "targets": {
        "desktop": {
          "context": "web",
          "engine": "tauri"
        }
      }
    }
  }
}
```

Switch to Electron anytime:

```bash
cargo run -- saola:app:target main desktop --engine electron
```

## 2. Install the shell & OS Keychain

- **Tauri (default)**:
  ```bash
  cargo run -- saola:add web native
  ```
  Installs `@tauri-apps/cli`, initializes `platforms/tauri/src-tauri`, adds `saola-tauri`, and registers `saola_tauri::{secure_get, secure_set, secure_delete}` in `platforms/tauri/src-tauri/src/lib.rs` for OS Keychain / Credential Manager token storage.
- **Electron**:
  ```bash
  cargo run -- saola:add web electron
  ```
  Creates `platforms/electron/` with `main.mjs`, `package.json`, and `@saolabs/electron`.

## 3. Configure CORS on your API server

Packaged desktop shells run from custom origins, so allow them in `src/config/cors.rs`:

| Engine | Desktop Origin |
|---|---|
| **Tauri** (macOS / Linux) | `tauri://localhost` |
| **Tauri** (Windows) | `http://tauri.localhost` |
| **Electron** | `app://saola` |

## 4. Development & Release builds

### Live development (`tauri dev`)

```bash
cargo run -q -- saola:export-dist
npx sao-dist --app main:desktop --mode app
cd platforms/tauri && npx tauri dev
```

### Release installers (`.dmg`, `.msi`, `.AppImage`)

```bash
SAOLA_DIST_API_URL=https://api.example.com cargo run -- saola:build desktop --release
```

`sao-dist` switches the client router to hash/file mode, points `App.Http` to `SAOLA_DIST_API_URL`, and switches `App.Auth` to Bearer tokens.
