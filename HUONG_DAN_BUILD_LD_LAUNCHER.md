# LD Launcher — Hướng dẫn build APK

Fork của **Starling 0.9.0** (Horizon Android — Minecraft Java 26.3 viết lại bằng Rust),
đổi tên thành **LD Launcher** (`com.lydung.ld`), icon tím neon, tinh chỉnh mượt hơn.

> **Tại sao không build trong sandbox này:** build cần ~19–25 GB đĩa + ~16 GB RAM
> (Android NDK, Rust toolchain, ~600 crate); sandbox chỉ có **20 GB đĩa / 1,9 GB RAM / 2 nhân**
> → sẽ đầy đĩa và tràn RAM giữa chừng. Dùng 1 trong 2 cách dưới đây.

---

## Cách 0 — Chỉ dùng điện thoại: GitHub Codespaces (khuyên dùng)

GitHub cho **miễn phí 60 giờ/tháng** Codespaces (máy ảo 4 nhân / 8 GB RAM / 32 GB đĩa)
chạy ngay trong trình duyệt điện thoại — đủ để áp patch và build.

1. Trình duyệt điện thoại → **github.com** → đăng ký/đăng nhập.
2. Mở **github.com/starling-client/starling** → bấm **Fork** → *Create fork*
   (code gốc 0.9.0 có sẵn trong fork của bạn).
3. **Tải file patch** `LD_Launcher_patch_v1.tar.gz` từ workspace này về điện thoại.
4. Trong fork của bạn: bấm **<> Code → Codespaces → Create codespace on starling**
   (nếu nhánh mặc định không phải `starling`, chọn đúng nhánh đó). Chờ môi trường mở.
5. Trong Codespace, kéo-thả (hoặc nút upload) `LD_Launcher_patch_v1.tar.gz` vào thư mục code.
6. Mở **Terminal** trong Codespace, chạy:
   ```bash
   tar -xzf LD_Launcher_patch_v1.tar.gz
   cp -r files/* . && cp -r files/.github . 2>/dev/null || true
   git add -A && git commit -m "LD Launcher: rebrand + smooth defaults"
   git push
   ```
7. **(Nên) Tạo khóa ký cố định** — chạy ngay trong terminal Codespace:
   ```bash
   keytool -genkeypair -v -keystore debug.keystore -alias horizon-debug \
     -keyalg RSA -keysize 2048 -validity 10000 -storepass android -keypass android -dname "CN=LD"
   base64 -w0 debug.keystore
   ```
   Copy chuỗi base64 → vào repo → **Settings → Secrets and variables → Actions →
   New repository secret** → tên `LD_KEYSTORE_BASE64`, dán chuỗi vào → *Add secret*.
   *(Bỏ qua cũng được, nhưng mỗi bản build sẽ ký bằng khóa khác nhau → phải gỡ app cũ khi cài bản mới.)*
8. Vào tab **Actions** → bật workflows nếu GitHub hỏi → chọn **ld-apk** → **Run workflow**.
9. Đợi **~40–90 phút** → vào trang kết quả → tải artifact **`ld-launcher-apk-arm64-v8a`**
   → giải nén → `ld-launcher-1.0.0-arm64-v8a.apk` → cài trên điện thoại.

**Mẹo:** Codespace cũng build trực tiếp được (bỏ qua bước 8–9):
```bash
yes | $ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager --install \
  "build-tools;35.0.0" "platforms;android-36" "ndk;28.2.13676358"
bash tools/ci/rustup_install.sh --profile minimal --component rust-src --target aarch64-linux-android
cargo install cargo-ndk --version 3.5.4 --locked
python3 tools/android_native_sdk.py prepare
RUSTFLAGS="-C prefer-dynamic" CARGO_BUILD_JOBS=3 \
  python3 packaging/android/build_apk.py --abi arm64-v8a --profile quick
# APK: target/android/ld-launcher-1.0.0-arm64-v8a.apk (chuột phải → Download)
```

## Cách 1 — Máy tính có sẵn: push source rồi để Actions build

1. Tạo repo GitHub mới (Private được) → upload thư mục `src/starling-0.9.0` **đã patch sẵn**
   từ workspace này (`git init && git add . && git commit && git push`).
2. Làm bước 7 (secret) ở trên nếu muốn ký cố định.
3. **Actions → ld-apk → Run workflow** → tải artifact như bước 9.

## Cách 2 — Build trên máy Linux của bạn (Ubuntu 24.04)

```bash
sudo apt install openjdk-25-jdk python3 unzip   # hoặc JDK temurin 25
# Android SDK cmdline-tools +:
yes | sdkmanager --install "build-tools;35.0.0" "platforms;android-36" "ndk;28.2.13676358"
# Rust:
bash tools/ci/rustup_install.sh --profile minimal --component rust-src --target aarch64-linux-android
cargo install cargo-ndk --version 3.5.4 --locked
# Build:
python3 tools/android_native_sdk.py prepare
RUSTFLAGS="-C prefer-dynamic" python3 packaging/android/build_apk.py --abi arm64-v8a --profile quick
# APK nằm ở: target/android/ld-launcher-1.0.0-arm64-v8a.apk
```

---

## Đã thay đổi gì so với Starling gốc

### Đổi tên (rebrand)
| Mục | Trước | Sau |
|---|---|---|
| Tên app | Starling | **LD Launcher** |
| Package ID | io.github.juanluci.starling | **com.lydung.ld** (cài song song với Starling) |
| Phiên bản | 0.9.0 (14) | **1.0.0 (1)** |
| Thư mục dữ liệu | `Starling/` | **`LDLauncher/`** |
| Icon | chim Starling | **cube tím neon + chữ LD** (8 kích thước + SVG) |
| Màu nhấn giao diện | tím nhạt #9a86ff | **tím neon #a855f7** |
| Màn hình chờ, tiêu đề, thông báo | "Starling" | "LD Launcher" |
| Tự cập nhật từ GitHub gốc | bật | **tắt** (tránh đề nghị cài Starling đè lên LD) |

### Mượt hơn (mặc định lần đầu mở app — `apply_mobile_defaults`)
| Cài đặt | Starling gốc | LD Launcher |
|---|---|---|
| Render distance (High/Mid/Low) | 10 / 8 / 6 | **8 / 6 / 4** |
| Simulation distance | 8 / 6 / 6 | **6 / 4 / 4** |
| Entity culling (không vẽ mob bị che) | tắt | **bật (luồng riêng)** |
| Particle culling | tắt | **bật (luồng riêng)** |
| Chunk upload mỗi frame | không giới hạn | **giới hạn 2–4** → hết giật khi chạy qua chunk mới |
| Màu accent | tím nhạt | tím neon |

Engine vốn đã có sẵn: ADPF (Android 13+), vote tần số quét khớp FPS cap,
`far_detail = Mobile`, `leaf_culling = Hidden` — LD Launcher giữ nguyên những tối ưu này.

## Lưu ý quan trọng

- **Cần tài khoản Microsoft sở hữu Minecraft Java** để chơi online; không có vẫn chơi **offline**
  được. Đăng nhập Microsoft trong bản tự build cần Azure App ID riêng (biến
  `HORIZON_MSA_CLIENT_ID` lúc build) — không có thì nút đăng nhập báo lỗi, chọn chơi offline.
- Lần đầu mở app sẽ **tải file game từ Mojang** (cần ~2 GB trống, Android 8+, GPU Vulkan).
- App cài **song song** với Starling gốc, dữ liệu riêng trong thư mục `LDLauncher/`.
- Giữ nguyên `LICENSE` (MIT) và `THIRD_PARTY_NOTICES.md` của dự án gốc — đừng xóa.
- Không phải sản phẩm của Mojang/Microsoft; Minecraft là nhãn hiệu của Mojang.

## Cấu trúc thư mục làm việc

```
/home/user/starling/
├── starling-0.9.0.zip            # bản gốc đã tải (67,6 MB)
├── src/starling-0.9.0/           # source ĐÃ PATCH (sẵn sàng push lên GitHub)
├── patch_ld.py                   # script rebrand + tinh chỉnh (chạy lại được)
├── make_icon.py                  # script vẽ icon tím neon
├── apply_ld_patch.py             # áp patch vào bản giải nén mới
├── LD_Launcher_patch_v1.tar.gz   # toàn bộ patch (35 file) — backup an toàn
└── ld_icon_preview.png           # xem trước icon
```
