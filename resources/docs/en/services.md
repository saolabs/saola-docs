---
title: Services & Wire Protocol
description: Cross-platform App.* runtime services, Saola HTTP wire protocol, envelope unwrapping, SSE live streams, auth token rotation, and .native.ts bridges.
---

# Services & Wire Protocol

Every Saola runtime (`@saolabs/client`, Tauri/Electron, iOS/macOS SwiftUI, and Android Jetpack Compose) implements an identical `App.*` service contract and HTTP wire protocol so shared business logic behaves the same everywhere.

## Built-in `App.*` runtime services

| Service | Purpose |
|---|---|
| `App.Http` | HTTP client (`get`, `post`, `put`, `patch`, `delete`, `upload`, `listen`) |
| `App.Router` | Route resolution (`href`) and screen navigation (`go`, `navigate`, `replace`, `back`, `current`, guards) |
| `App.Auth` | Session restore, user state, rotating Bearer refresh tokens, tab sync |
| `App.Store` | Reactive session RAM store (TTL in minutes) |
| `App.Storage` | Persistent JSON key-value store (TTL in seconds) |
| `App.Event` | Messages between modules that do not know each other |
| `App.Helper` | Translation lookup (`trans`, `text`) and the string and array helpers also available in templates |
| `App.Logger` | Structured logging to the console / `os.Logger` / `android.util.Log`, with a 500-entry history |
| `App.Native` | Device features: files, camera, clipboard, sharing, location, biometrics, notifications, audio |

> **Up to `@saolabs/client` 1.22.0**, two services fall short in the browser: `App.Storage` keeps its values in memory only, so they are gone after a reload ([State & Storage](state) shows how to keep a setting), and `App.Logger` does not exist, so a script that calls it stops there.

## HTTP wire protocol & response envelopes

Every request sent by `App.Http` carries:

- `X-Sao-Response: json` and `X-Saola-Client: 2`: the data of a page instead of its HTML, in the envelope below
- `X-Saola-View-Revision`: the version of the routes and settings the page was loaded with
- `Accept-Language: <locale>` and `X-Saola-Language: <scope>;<locale>=<rev>`: the language, and the dictionary the client already has
- `Accept: application/json`: on every request that writes, and on all requests of iOS and Android apps

When requesting a page route, the server returns a canonical envelope marked with `X-Saola-Envelope: 1`:

```json
{
  "data": { "todos": [] },
  "view": "web.modules.todos.index",
  "auth": {
    "version": 1,
    "defaultGuard": "web",
    "guards": { "web": { "user": { "id": "01a2cda1-bff1-7a4f-ae65-485b468d3244", "name": "An" } } }
  },
  "locale": "en"
}
```

`site` is there too when the handler sets it.

### Session race protection (`auth.revision`)

Before each request dispatches, the client snapshots `auth.revision`. A response only runs `auth.sync(response.auth)` if it comes from the same origin (on iOS and Android, from `apiUrl`) **and** `auth.revision` has not changed while the request was in flight — preventing slow background requests from resurrecting stale sessions after login or logout.

## Calling APIs & handling validation errors

```ts
try {
    const res = await App.Http.post(href('api.todos.store'), { title })
    setItems([...items, res.data.todo])
} catch (err: any) {
    setError(err.message ?? 'Request failed')
}
```

`res.status` is `true` for HTTP 2xx. An error status (422, for example) is **thrown** as an `Error`: `err.message` is the server message and `err.response.data` keeps the per-field `errors`.

The web client gives up after 10 seconds; `{ timeout: 30000 }` as the last argument waits longer. Asking the same address again with the same method cancels the first request, unless the second has `{ dedupe: 'parallel' }`.

- **Web SSR mode**: automatically includes same-origin cookies. There is no CSRF token to send: the server checks where a write comes from (see [Authentication](auth)).
- **Packaged `dist` / Native mode**: targets configured `apiUrl` with `Authorization: Bearer <access_token>` and no cookie. An access token with less than 30 seconds left is swapped for a new one before the request goes out. iOS and Android also do that after a `401` and send the request once more.
- **Browser multi-tab SSR sync**: `AuthTabSync` listens on `BroadcastChannel` + tab focus/visibility events to check server session identity and cleanly reload if another tab logged in or out.

## Uploading a file

Let the person pick a file with `App.Native`, then pass the returned `name` to `App.Http.upload`. The same code runs on the web, iOS and Android:

```ts
async function sendPhoto(): Promise<void> {
    const photo = await App.Native.pickImage()
    if (!photo.ok) return
    const res = await App.Http.upload(href('api.photos.store'), 'photo', photo['name'], { album: 'trip' })
    setPhotos([...photos, res.data.photo])
}
```

The arguments are the address, the form field that carries the file, the file name and the other fields.

## Downloading a file

Link to the `api` route that sends the file:

```sao
<a href="{{ href('api.files.download', { id: file.id }) }}" data-nav="false">Download</a>
```

In a browser this is a normal download. SwiftUI and Compose apps fetch the file with the login of the app and open it (`saola-native` 0.4.12 or newer):

| App | What happens |
|---|---|
| iOS | The file opens inside the app, with buttons to save or share it |
| Android | A file sent as `attachment` goes to Downloads (Android 10 or newer), then opens in an app that can read it |
| macOS | A file sent as `attachment` asks where to be saved; any other opens in its usual app |

Name the file in `Content-Disposition`; a name with accents goes in `filename*=UTF-8''…`, not in `filename=`.

A browser follows a link without a token, so a route that needs a login must [accept the session too](auth). A Tauri, Electron or static build has no session either: give the link a signed address that expires (`url::temporary_signed_route`).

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

SwiftUI and Compose apps can do more with sound: `playAudio(name, seconds)` starts later in the file, `pauseAudio` and `stopAudio` control it, `audioStatus` returns `playing`, `position` and `duration`, and `App.Http.download(url, name)` first saves a file of the server as `name`. Browsers have none of these, and the types of `@saolabs/client` leave them out up to 1.22.0: call them as `(App.Native as any).pauseAudio()` in a `<script ios macos android setup>`.

## Live updates (`listen`)

`App.Http.listen` opens a Server-Sent Events stream and calls your function with the parsed JSON of each message. This works on the web, iOS and Android:

```sao
@state items: any[] = []

<script setup lang="ts">
function addItem(item: any): void {
    setItems([...items, item])
}

function mounted(): void {
    App.Http.listen(href('api.events.stream'), addItem)
}
</script>
```

A lost connection is opened again after 1 second, then 2, 4 and so on up to 15, with the Bearer token where the app uses one.

**iOS and Android** open the stream when the screen appears and close it when the screen leaves or the app goes to the background. Pass a function of the script that takes one parameter and is not `async`, and keep the script to functions only: a variable outside them turns `listen` off (up to `saola-native` 0.4.16).

**In the browser** the stream stays open until you close it, listen to the same address again, or the server answers `401` or `403`. `listen` returns the function that closes it:

```sao
@state items: any[] = []
@cache(false)

<script web setup lang="ts">
let stop: (() => void) | null = null

function mounted(): void {
    stop = App.Http.listen(href('api.events.stream'), (item: any) => setItems([...items, item]))
}

function unmounted(): void {
    stop?.()
}
</script>
```

`@cache(false)` lets go of the page when the reader leaves, so `unmounted()` runs right away instead of when the kept page is dropped.

## Platform-specific service bridges (`.native.ts`)

If a module imports browser-only DOM globals (`document`, `window`, `canvas`) or web-only npm packages, place a sibling `<name>.native.ts` file next to `<name>.ts` exporting the exact same functions:

```text
resources/saola/web/app/services/
├── export-pdf.ts          # Bundled by Vite for Web & Tauri
└── export-pdf.native.ts   # Picked by iOS, Android and other native builds
```

For custom Swift/Kotlin system calls on mobile, declare `declare function` stubs and pair them with `*.native.swift` / `*.native.kt`.
