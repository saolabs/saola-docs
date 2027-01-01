---
title: Desktop
description: Package any Saola context into a desktop app with Tauri (default) or Electron, keep tokens in the OS keychain, and set up CORS.
---

# Desktop

Saola packages any `.sao` context into a desktop app with **Tauri** (default) or **Electron**, reusing your stylesheets, router, and `App.*` services. **`saola-ui` is optional** if you already use HTML/CSS/Tailwind. On a Mac the same views can also become a [SwiftUI app](native) without a WebView.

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
saola app:target main desktop --engine electron
```

## 2. Install the shell & OS Keychain

- **Tauri (default)**:
  ```bash
  saola add web native
  ```
  Installs `@tauri-apps/cli`, initializes `platforms/tauri/src-tauri`, adds `saola-tauri`, and writes its setup in `platforms/tauri/src-tauri/src/lib.rs`: tokens in the OS Keychain / Credential Manager, links and sign-in in the person's own browser.
- **Electron**:
  ```bash
  saola add web electron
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
saola build main:desktop --codegen-only   # static bundle in build/tauri/<context>
cd platforms/tauri && npx tauri dev
```

Run the first command again after changing a view.

### Release installers (`.dmg`, `.msi`, `.AppImage`)

```bash
saola build desktop --release
```

The app calls the address in `SAOLA_DIST_API_URL`, which you keep in `.env.production`. The build stops if that would be `localhost`. The bundle uses the hash router, and `App.Auth` uses Bearer tokens.

## 5. Links and Google sign-in in the browser

In a Tauri app with `saola-tauri` 0.2, a link to another website opens in the person's own browser, and so does `App.Native.openUrl(url)`. `href()` to a page of another context gives the full address of your website, so it opens there too.

Google refuses sign-in inside a web view, so `App.Auth.oauth` also uses the browser. The browser comes back to the app through a URL scheme, which `saola add native` registers in `tauri.conf.json`:

```json
{ "plugins": { "deep-link": { "desktop": { "schemes": ["myapp"] } } } }
```

The view and the server side are in [Authentication](auth). The scheme reaches an installed app, not `tauri dev`.

An app created earlier needs `cargo add saola-tauri@0.2` in `platforms/tauri/src-tauri`, that `plugins` entry, and this start of `src/lib.rs`:

```rust
saola_tauri::browser(tauri::Builder::default())
    .invoke_handler(tauri::generate_handler![
        saola_tauri::secure_get,
        saola_tauri::secure_set,
        saola_tauri::secure_delete,
        saola_tauri::open_url,
        saola_tauri::sign_in,
    ])
```

This has been run on macOS. The Windows and Linux code has not been tested on real machines yet.

### Linux packages

- An app name with accents breaks the `.deb`. Give an ASCII `productName` in `platforms/tauri/src-tauri/tauri.linux.conf.json`.
- An AppImage does not register the URL scheme, so the browser cannot return to the app after sign-in.

## 6. Windows and Linux without a WebView

The `native` engine draws a view with GTK 4 on Linux and WinUI 3 on Windows. It is at an early stage, and most apps cannot use it yet:

- A view can use a layout, but child components, `saola-ui`, `trans()`, imported `.ts` files, `<select>`, `<textarea>`, `<table>` and `<svg>` stop the build with `UNSUPPORTED`.
- Scripts may call `href`, `go`, `App.Auth`, `App.Http` and `App.Native`, but not `App.Store`, `App.Storage` or `App.Event`.
- The GTK version has been run on Linux. The WinUI version compiles but has never been run on Windows.

`saola config:init --preset native` picks this engine for both systems. To ship there today, put them on Tauri:

```bash
saola app:target main windows --engine tauri
saola app:target main linux --engine tauri
```
