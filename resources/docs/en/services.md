---
title: Services & Wire Protocol
description: Cross-platform App.* runtime services, Saola HTTP wire protocol, envelope unwrapping, SSE live streams, auth token rotation, and .native.ts bridges.
---

# Services & Wire Protocol

Every Saola runtime (`@saolabs/client`, Tauri/Electron, iOS/macOS SwiftUI, and Android Jetpack Compose) implements an identical `App.*` service contract and HTTP wire protocol so shared business logic behaves the same everywhere.

## Built-in `App.*` runtime services

| Service | Purpose |
|---|---|
| `App.API.getHttpService()` / `App.Http` | Named-route & URL HTTP client (`get`, `post`, `put`, `patch`, `delete`, `upload`, `listen`) |
| `App.Router` | Route resolution (`href`) and screen navigation (`go`, `navigate`, `replace`, `back`, `current`, guards) |
| `App.Auth` | Session restore, user state, rotating Bearer refresh tokens, tab sync |
| `App.Store` | Reactive session RAM store (TTL in minutes) |
| `App.Storage` | Persistent JSON key-value store (TTL in seconds) |
| `App.Event` | Decoupled publish/subscribe event bus |
| `App.Helper` | Translation lookup (`trans`, `text`) and the string and array helpers also available in templates |
| `App.Logger` | Structured logging to the console / `os.Logger` / `android.util.Log`, with a 500-entry history |
| `App.Native` | Device features: files, camera, clipboard, sharing, location, biometrics, notifications, audio |

> **Up to `@saolabs/client` 1.21.0**, two services fall short in the browser: `App.Storage` keeps its values in memory only, so they are gone after a reload, and `App.Logger` does not exist. The next release has both. [State & Storage](state) shows how to keep a setting until then.

## HTTP wire protocol & response envelopes

Every request sent by `App.Http` / `App.API.getHttpService()` automatically attaches:

- `Accept: application/json`
- `X-Saola-Client: 2`
- `X-Sao-Response: json`
- `Accept-Language: <locale>` and `X-Saola-Language: <scope>;<locale>=<rev>`

When requesting a page route, the server returns a canonical envelope marked with `X-Saola-Envelope: 1`:

```json
{
  "data": { "todos": [] },
  "view": "web.modules.todos.index",
  "auth": { "user": { "id": 1, "name": "An" } },
  "i18n": { "locale": "en", "scope": "web:...", "revision": 1797523812 }
}
```

### Session race protection (`auth.revision`)

Before each request dispatches, the client snapshots `auth.revision`. A response only runs `auth.sync(response.auth)` if it originates from `apiURL` (or same-origin web) **and** `auth.revision` has not changed while the request was in flight — preventing slow background requests from resurrecting stale sessions after login or logout.

## Calling APIs & handling validation errors

```ts
const url = App.Router.href('api.todos.store')
try {
    const res = await App.Http.post(url, { title })
    setItems([...items, res.data.todo])
} catch (err: any) {
    setError(err.message ?? 'Request failed')
}
```

`res.status` is `true` for HTTP 2xx. An error status (422, for example) is **thrown** as an `Error`: `err.message` is the server message and `err.response.data` keeps the per-field `errors`.

- **Web SSR mode**: automatically includes same-origin cookies. There is no CSRF token to send: the server checks where a write comes from (see [Authentication](auth)).
- **Packaged `dist` / Native mode**: targets configured `apiUrl` with `Authorization: Bearer <access_token>` (`credentials: 'omit'`), refreshes short-lived access tokens (`15m`) cleanly inside a `30s` expiry buffer using single-use rotating refresh tokens (`30d`), and retries once on `401`.
- **Browser multi-tab SSR sync**: `AuthTabSync` listens on `BroadcastChannel` + tab focus/visibility events to check server session identity and cleanly reload if another tab logged in or out.

## Uploading a file

Let the person pick a file with `App.Native`, then pass the returned `name` to `App.Http.upload`. The same code runs on the web, iOS and Android:

```ts
async function sendPhoto(): Promise<void> {
    const photo = await App.Native.pickImage()
    if (!photo.ok) return
    const res = await App.Http.upload(App.Router.href('api.photos.store'), 'photo', photo['name'], { album: 'trip' })
    setPhotos([...photos, res.data.photo])
}
```

The arguments are the address, the form field that carries the file, the file name and the other fields.

## Device features (`App.Native`)

Every `App.Native` method is asynchronous and returns `{ ok, error, ... }`. A feature the device lacks, or a permission the person refuses, gives `ok: false` instead of throwing:

```ts
const shared = await App.Native.share('https://example.com')
if (!shared.ok) setMessage(shared.error)
```

| Group | Methods |
|---|---|
| Files | `pickFile`, `pickImage`, `writeFile`, `readFile`, `deleteFile`, `listFiles` |
| Camera and sound | `capture`, `startRecording`, `stopRecording`, `playAudio`, `speak` |
| Device | `info`, `status`, `location`, `motion`, `torch`, `vibrate`, `keepAwake`, `authenticate` |
| Sharing | `copy`, `paste`, `share`, `openUrl`, `pickContact`, `notify` |
| Time | `sleep(ms)`, to wait or poll without a timer |

`App.Native.info()` includes a new `uuid`, the `timezone` and `today`. `sleep`, `info` with these fields and `App.Http.upload` need `@saolabs/client` 1.19 or newer.

## Live SSE streams (`listen`)

Subscribe to Server-Sent Events bound automatically to view and foreground/background lifecycles:

```ts
const stop = App.API.getHttpService().listen(
    App.Router.href('api.events.stream'),
    (item) => {
        setItems((prev) => [...prev, item])
    },
)
```

The function receives the parsed JSON of each message. When the app moves to the background or a tab hides, streams close cleanly; on resume they reconnect automatically (`1s → 15s` exponential backoff) with Bearer headers intact for `apiURL`.

## Platform-specific service bridges (`.native.ts`)

If a module imports browser-only DOM globals (`document`, `window`, `canvas`) or web-only npm packages, place a sibling `<name>.native.ts` file next to `<name>.ts` exporting the exact same functions:

```text
resources/saola/web/app/services/
├── export-pdf.ts          # Bundled by Vite for Web & Tauri
└── export-pdf.native.ts   # Selected automatically by rust-saoc native-build
```

For custom Swift/Kotlin system calls on mobile, declare `declare function` stubs and pair them with `*.native.swift` / `*.native.kt`.
