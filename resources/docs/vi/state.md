---
title: State & Các tầng lưu trữ
description: State cục bộ (@state, @computed), store reactive trong RAM (App.Store), lưu trữ bền vững (App.Storage), OS Keychain và Event Bus.
---

# State & Các tầng lưu trữ

Saola tách bạch rõ ràng trạng thái phản ứng trong view, kho RAM dùng chung, lưu trữ bền vững qua các lần khởi động và kho bảo mật hệ điều hành trên cả Web, SwiftUI và Jetpack Compose.

| Tầng | API | Vòng đời & TTL | Nơi lưu | Tự vẽ lại UI? |
|---|---|---|---|---|
| Cục bộ view | `@state`, `@computed` | Trong thời gian mount view | Thể hiện component | Có |
| RAM phiên chạy | `App.Store` | Theo phiên (`TTL` tính bằng **phút**) | Bộ nhớ RAM | Có trên iOS và Android; trên web thì qua `subscribe` |
| Bền vững | `App.Storage` | Qua các lần mở lại app trên iOS và Android (`TTL` tính bằng **giây**); trên web xem mục 3 | `UserDefaults` / `SharedPreferences` | Không |
| Bí mật xác thực | `App.Auth` (`SaolaAuth.store`) | Tới khi đăng xuất / xoay vòng | Keychain / Android Keystore AES-GCM / `safeStorage` của Electron | Có (`authRevision` / `@useAuth`) |

## 1. Phản ứng cục bộ (`@state` và `@computed`)

Khai báo biến phản ứng ở đầu tệp `.sao`:

```sao
@props { initial: number = 0 }
@state count: number = initial
@computed doubled: number = count * 2

<template>
    <button @click(setCount(count + 1))>
        {{ count }} × 2 = {{ doubled }}
    </button>
</template>
```

- Mỗi `@state name: Type = value` tạo hàm cập nhật `setName(nextValue)` (`setCount`, `setDrawerOpen`).
- `@computed` tự tính lại mỗi khi prop hoặc state phụ thuộc thay đổi.

## 2. Kho phản ứng dùng chung trong RAM (`App.Store`)

`App.Store` giữ những giá trị nhiều màn hình cùng dùng trong lúc app chạy, kèm thời hạn tùy chọn (`TTL` tính bằng **phút**):

```ts
// Ghi kèm TTL tùy chọn (phút)
App.Store.set('cart.count', 3, 60)

// Đọc; khóa không có hoặc đã hết hạn thì nhận null
const count = App.Store.get('cart.count') ?? 0
```

Trên iOS và Android, template đọc `App.Store.get('cart.count')` tự vẽ lại mỗi khi khóa đó đổi.

Trang web thì do server vẽ trước, mà server không có kho này, nên template trên web không đọc được nó. Hãy chép giá trị vào một state và theo dõi khóa:

```sao
@state cart: number = 0

<script web setup lang="ts">
let stop: (() => void) | null = null

function mounted(): void {
    setCart(App.Store.get('cart.count') ?? 0)
    stop = App.Store.subscribe('cart.count', (value: any) => setCart(value ?? 0))
}

function unmounted(): void {
    stop?.()
}
</script>
```

Ghi một khóa nhiều lần liên tiếp thì các hàm theo dõi chỉ chạy một lần.

## 3. Lưu trữ bền vững (`App.Storage`)

Trên iOS và Android, dùng `App.Storage` cho tùy chọn người dùng, bản nháp form và cài đặt cục bộ (tuyệt đối không lưu token xác thực):

```ts
// Lưu kèm TTL tùy chọn (giây)
App.Storage.set('prefs.sidebar_collapsed', true, 86400)

const collapsed = App.Storage.get('prefs.sidebar_collapsed') ?? false
App.Storage.remove('prefs.sidebar_collapsed')
```

Mục hết hạn được dọn khi đọc tới.

### Trên web

Tới `@saolabs/client` 1.22.0, `App.Storage` trên trình duyệt chính là kho trong bộ nhớ của `App.Store`: tải lại trang là mất. Muốn giữ một thiết lập ở đó, dùng `StorageService` mà client xuất ra, đặt trong một module của bạn. Nó ghi vào `localStorage`, nơi các tab của cùng một site dùng chung:

```ts
// resources/saola/_common/prefs.ts
import { StorageService } from '@saolabs/client'

const storage = StorageService.instance()

export function saveTheme(theme: string): void {
    storage.set('prefs.theme', theme)
}

export function savedTheme(): string {
    return storage.get('prefs.theme', 'light') ?? 'light'
}
```

View nạp nó bằng `@import({ saveTheme, savedTheme } from '@common/prefs')`. Nếu app còn chạy trên iOS hoặc Android, viết một bản cùng các hàm đó nhưng gọi `App.Storage`, đặt trong `prefs.native.ts` ngay bên cạnh: bản build native tự chọn tệp này. TTL của `StorageService` cũng tính bằng giây. `export()` trả về nội dung dạng JSON và `import(json)` khôi phục lại.

> Tới `saola-native` 0.4.16, iOS và Android bỏ qua TTL của `App.Store` và `App.Storage` trong module `.ts`, và trong script có biến nằm ngoài hàm. Ở những chỗ đó hãy tự lưu kèm thời điểm.

## 4. Kho bảo mật OS (`SaolaAuth.store`)

Access token và refresh token **không bao giờ** ghi vào `App.Storage`, `localStorage`, `UserDefaults` hay HTML SSR:

- **Web SSR**: cookie phiên HttpOnly, script không đọc được.
- **Tauri**: keychain của hệ thống, qua các lệnh Rust chỉ nhận khóa `saola.*` (`secure_get`, `secure_set`, `secure_delete`).
- **Electron**: một tệp mã hóa bằng `safeStorage` của Electron.
- **iOS / macOS (`SaolaNative`)**: Security Keychain (`AfterFirstUnlockThisDeviceOnly`).
- **Android (`SaolaNative`)**: Android Keystore AES-GCM.

## 5. Event bus (`App.Event`)

Phát và lắng nghe sự kiện tách rời giữa các module đang chạy:

```ts
const off = App.Event.on('todos:updated', () => refreshList())
App.Event.emit('todos:updated')
off()   // ngừng lắng nghe
```
