# Plus+ Client

Client QoL/HUD untuk Minecraft Bedrock Android, ditulis pakai Rust.

> Status: tahap perencanaan

## Fitur
- [ ] FPS Display
- [ ] CPS Counter
- [ ] Fullbright
- [ ] Fitur lain menyusul

## Target
- Android ARM64 (arm64-v8a)
- Minecraft Bedrock asli (versi menyusul)

## Teknologi
- Library native `.so` (`cdylib`)
- Hook `eglSwapBuffers` untuk render
- `egui` + `egui_glow` untuk menu dan HUD

## Build
Bisa dari HP lewat Termux, atau pakai GitHub Actions.

    cargo build --release --target aarch64-linux-android

## Catatan
- Butuh loader/launcher mod untuk memuat library.
- Update Minecraft bisa bikin client rusak.
- Tidak berisi cheat.
- Tidak berafiliasi dengan Mojang atau Microsoft.