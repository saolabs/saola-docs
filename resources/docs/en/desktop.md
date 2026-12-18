---
title: Desktop
description: Packaging any Saola context into a Tauri or Electron desktop application using sao-dist.
---

# Desktop

Saola packages any `.sao` context as a desktop application using **Tauri** (default) or **Electron**, reusing your existing stylesheets, router and `App.*` services.

## Configuring desktop in `sao.config.json`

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

You can also target Electron via `saola:app:target main desktop --engine electron`.

## Running in development

1. Export the runtime route table and bundle the app assets with `sao-dist`:
   ```bash
   cargo run -q -- saola:export-dist
   npx sao-dist --app main:desktop --mode app
   ```
2. Launch Tauri dev mode:
   ```bash
   cd platforms/tauri && npx tauri dev
   ```

## Building a desktop installer

Run a single command from the project root:

```bash
SAOLA_DIST_API_URL=https://api.example.com cargo run -- saola:build desktop --release
```

`sao-dist` switches the client router to hash mode (or static file resolution), points `App.Http` at `SAOLA_DIST_API_URL`, and switches `App.Auth` to Bearer token mode.

### Next steps

Compile directly to SwiftUI and Jetpack Compose without a WebView in [Native Apps](native).
