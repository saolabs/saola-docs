---
title: Kiểm thử (Testing)
description: Viết kiểm thử tích hợp SSR bằng Rust, kiểm tra nhanh native-build và kiểm thử đồng bộ đa nền tảng.
---

# Kiểm thử (Testing)

Ứng dụng Saola có thể được kiểm thử toàn diện qua ba lớp: kiểm thử HTTP/SSR bằng Rust, chạy thử `native-build` của trình biên dịch và kiểm thử đồng bộ thư viện giao diện.

## Bước 1: Kiểm thử HTTP & SSR bằng Rust

Dùng `laravel::testing::prelude::*` trong thư mục `tests/` để kiểm tra HTML SSR, JSON envelope, route đa ngôn ngữ, mã lỗi `404` và endpoint API mà không cần mở cổng mạng thật:

```rust
use laravel::testing::prelude::*;

#[laravel::test]
async fn home_renders_in_every_language(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("One view. Every screen.");
    app.get("/vi")
        .await
        .assert_ok()
        .assert_see("Một view. Mọi màn hình.");
}

#[laravel::test]
async fn spa_requests_receive_json_envelope(app: Application) {
    app.get("/docs/introduction")
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_see("\"view\":\"web.modules.docs.show\"");
}
```

Chạy toàn bộ unit test và integration test:

```bash
cargo test
```

## Bước 2: Kiểm tra biên dịch native không cần mở Xcode hay Gradle

Trước khi commit thay đổi ở `.sao` hoặc CSS, chạy `rust-saoc native-build` để bắt ngay thuộc tính CSS chưa hỗ trợ, selector xuyên component hoặc block bị thiếu chỉ trong vài giây:

```bash
rust-saoc native-build resources/saola/web/views \
  --out=/tmp/gen-swift \
  --runtime=storage/saola/dist-runtime.json \
  --context=web \
  --emit=swiftui \
  --css-dir=resources/saola/web/assets/css

rust-saoc native-build resources/saola/web/views \
  --out=/tmp/gen-compose \
  --runtime=storage/saola/dist-runtime.json \
  --context=web \
  --emit=compose \
  --css-dir=resources/saola/web/assets/css
```

Đảm bảo cả hai lệnh đều kết thúc với dòng `0 view chưa hỗ trợ`.

## Bước 3: Kiểm tra đồng bộ `saola-ui` và `saola-native`

Khi sửa component trong `saola-ui` hoặc runtime trong `saola-native`:

```bash
# Kiểm tra token và manifest đồng bộ 4 đích trong saola-ui
(cd saola-ui && cargo run --manifest-path xtask/Cargo.toml -- check)
(cd saola-ui && cargo test --all-features)
(cd saola-ui/resources/swift && swift test)

# Chạy kiểm thử hợp đồng runtime native
(cd saola-native && cargo test)
(cd saola-native/swift && swift test)
```

## Bước 4: Đối chiếu hiển thị thực tế

Bật server web (`cargo run -- serve`) song song với bản app native (`cargo run -- saola:build main:macos` hoặc `main:ios`), sau đó đối chiếu bố cục ở độ rộng desktop (`>= 900px`) và màn hẹp (`390px`).
