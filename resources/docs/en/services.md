---
title: Services & Wire Protocol
description: Cross-platform App.* runtime services, Saola HTTP wire protocol, envelope unwrapping, SSE live streams, auth token rotation, and .native.ts bridges.
---

# Services & Wire Protocol

Every Saola runtime (`@saolabs/client`, Tauri/Electron, iOS/macOS SwiftUI, and Android Jetpack Compose) implements an identical `App.*` service contract and HTTP wire protocol so shared business logic behaves the same everywhere.

## Built-in `App.*` runtime services

| Service | Purpose |
|---|---|
| `App.API.getHttpService()` / `App.Http` | Named-route & URL HTTP client (`get`, `post`, `put`, `patch`, `delete`, `listen`) |
| `App.Router` | Route resolution (`href`) and screen navigation (`go`, `replace`, `back`, guards) |
| `App.Auth` | Session restore, user state, rotating Bearer refresh tokens, tab sync |
| `App.Store` | Reactive session RAM store (TTL in minutes) |
| `App.Storage` | Persistent JSON key-value store (TTL in seconds) |
| `App.Event` | Decoupled publish/subscribe event bus |
| `App.I18n` | Translation lookup (`trans` / `text`), locale catalog sync |
| `App.Logger` | Structured console / `os.Logger` / `android.util.Log` + 500-entry ring buffer |
| `App.Native` | Platform utilities (`openUrl`, keychain/clipboard hooks) |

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

- **Web SSR mode**: automatically includes same-origin cookies and CSRF tokens.
- **Packaged `dist` / Native mode**: targets configured `apiUrl` with `Authorization: Bearer <access_token>` (`credentials: 'omit'`), refreshes short-lived access tokens (`15m`) cleanly inside a `30s` expiry buffer using single-use rotating refresh tokens (`30d`), and retries once on `401`.
- **Browser multi-tab SSR sync**: `AuthTabSync` listens on `BroadcastChannel` + tab focus/visibility events to check server session identity and cleanly reload if another tab logged in or out.

## Live SSE streams (`listen`)

Subscribe to Server-Sent Events bound automatically to view and foreground/background lifecycles:

```ts
const stop = App.API.getHttpService().listen(
    App.Router.href('api.events.stream'),
    (event) => {
        setItems((prev) => [...prev, event.data])
    },
)
```

When the app moves to the background or a tab hides, streams close cleanly; on resume they reconnect automatically (`1s → 15s` exponential backoff) with Bearer headers intact for `apiURL`.

## Platform-specific service bridges (`.native.ts`)

If a module imports browser-only DOM globals (`document`, `window`, `canvas`) or web-only npm packages, place a sibling `<name>.native.ts` file next to `<name>.ts` exporting the exact same functions:

```text
resources/saola/web/app/services/
├── export-pdf.ts          # Bundled by Vite for Web & Tauri
└── export-pdf.native.ts   # Selected automatically by rust-saoc native-build
```

For custom Swift/Kotlin system calls on mobile, declare `declare function` stubs and pair them with `*.native.swift` / `*.native.kt`.
