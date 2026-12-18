---
title: State & Các tầng lưu trữ
description: State cục bộ (@state, @computed), store reactive trong RAM (App.Store), lưu trữ bền vững (App.Storage), OS Keychain và Event Bus.
---

# State & Các tầng lưu trữ

Saola tách bạch rõ ràng trạng thái phản ứng trong view, kho RAM dùng chung, lưu trữ bền vững qua các lần khởi động và kho bảo mật hệ điều hành trên cả Web, SwiftUI và Jetpack Compose.

| Tầng | API | Vòng đời & TTL | Nơi lưu | Tự vẽ lại UI? |
|---|---|---|---|---|
| Cục bộ view | `@state`, `@computed` | Trong thời gian mount view | Thể hiện component | Có |
| RAM phiên chạy | `App.Store` | Theo phiên (`TTL` tính bằng **phút**) | Bộ nhớ RAM + signal phản ứng | Có (`SaolaAppState` / Web signals) |
| Bền vững | `App.Storage` | Qua các lần mở lại app (`TTL` tính bằng **giây**) | `localStorage` / `UserDefaults` / `SharedPreferences` | Khi đăng ký listener (`on`) |
| Bí mật xác thực | `App.Auth` (`SaolaAuth.store`) | Tới khi đăng xuất / xoay vòng | Keychain / Android Keystore AES-GCM / Tauri SafeStorage | Có (`authRevision` / `@useAuth`) |

## 1. Phản ứng cục bộ (`@state` và `@computed`)

Khai báo biến phản ứng ở đầu tệp `.sao`:

```sao
@prop initial: number = 0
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

`App.Store` lưu dữ liệu dùng chung trong phiên chạy với TTL lười tính bằng **phút** và gộp lượt thông báo (`batch subscribe`):

```ts
// Ghi kèm TTL tùy chọn (phút)
App.Store.set('cart.count', 3, 60)

// Đọc kèm giá trị mặc định
const count = App.Store.get('cart.count', 0)

// Lắng nghe thay đổi (gộp theo batch)
const stop = App.Store.subscribe('cart.count', (next) => {
    setBadgeCount(next)
})
```

Trên SwiftUI và Jetpack Compose, mọi view đọc `App.Store` tự động theo dõi `storeRevision` / Compose Snapshot nên giao diện tự cập nhật mà không cần callback thủ công.

## 3. Lưu trữ bền vững (`App.Storage`)

Dùng `App.Storage` cho tùy chọn người dùng, bản nháp form và cài đặt cục bộ (tuyệt đối không lưu token xác thực):

```ts
// Lưu kèm TTL tùy chọn (giây)
App.Storage.set('prefs.sidebar_collapsed', true, 86400)

const collapsed = App.Storage.get('prefs.sidebar_collapsed', false)
App.Storage.remove('prefs.sidebar_collapsed')

// Sao lưu / khôi phục JSON
const snapshot = App.Storage.export()
App.Storage.importJSON(snapshot)
```

- Phát sự kiện `set`, `set:<key>`, `remove`, `clear`, `import`, `restore`.
- Tự động dọn mục hết hạn khi đọc.

## 4. Kho bảo mật OS (`SaolaAuth.store`)

Access token và refresh token **không bao giờ** ghi vào `App.Storage`, `localStorage`, `UserDefaults` hay HTML SSR:

- **Web SSR**: cookie phiên HttpOnly + CSRF header.
- **Tauri / Electron**: `KeychainTokenStorage` gọi lệnh Rust (`secure_get`, `secure_set`, `secure_delete` giới hạn tiền tố `saola.*`).
- **iOS / macOS (`SaolaNative`)**: Security Keychain (`AfterFirstUnlockThisDeviceOnly`).
- **Android (`SaolaNative`)**: Android Keystore AES-GCM.

## 5. Event bus (`App.Event`)

Phát và lắng nghe sự kiện tách rời giữa các module đang chạy:

```ts
const off = App.Event.on('todos:updated', () => refreshList())
App.Event.emit('todos:updated')
```

### Bước tiếp theo

Tìm hiểu giao thức HTTP, phong bì JSON, SSE live stream và cặp tệp `.native.ts` tại [Dịch vụ & Giao thức mạng](services).
