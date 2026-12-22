# Plus+ Client

Client QoL/HUD gratis dan open source untuk Minecraft Bedrock Android, ditulis pakai Rust, dengan dukungan plugin Rust dan C++.

> **Status:** tahap awal pengembangan. Belum ada rilis.

## Daftar Isi
- [Fitur](#fitur)
- [Kebutuhan](#kebutuhan)
- [Cara Pasang](#cara-pasang)
- [Plugin](#plugin)
- [Build dari Source](#build-dari-source)
- [Struktur Project](#struktur-project)
- [Roadmap](#roadmap)
- [Kontribusi](#kontribusi)
- [Lisensi](#lisensi)

## Fitur
Semua masih dalam rencana.

| Fitur | Keterangan |
|---|---|
| FPS Display | Menampilkan FPS secara real-time |
| CPS Counter | Menghitung tap per detik |
| Fullbright | Area gelap jadi terang |
| Plugin | Tambah fitur sendiri pakai Rust atau C++ |

## Kebutuhan
- Android 9 ke atas
- HP ARM64 (arm64-v8a)
- Minecraft Bedrock asli dari Google Play
- LeviLauncher

## Cara Pasang
Berlaku setelah rilis pertama.

1. Download `libplusclient.so` dari halaman Releases.
2. Buka LeviLauncher, tambahkan file itu sebagai mod.
3. Jalankan Minecraft lewat LeviLauncher.

## Plugin
Plugin adalah file `.so` (ARM64) yang berkomunikasi dengan client lewat C ABI.

- Rust: crate `plus-api`
- C++: header `plus_api.h`

Rancangan awal (bisa berubah):

    // C++
    extern "C" void plus_on_load(const PlusApi* api);
    extern "C" void plus_on_render(const PlusApi* api);
    extern "C" void plus_on_unload();

**Peringatan:** plugin punya akses penuh ke proses game. Pasang hanya plugin yang kamu percaya.

## Build dari Source
Butuh Rust dan Android NDK. Set linker NDK di `.cargo/config.toml`.

    rustup target add aarch64-linux-android
    cargo build --release --target aarch64-linux-android

Kalau cuma punya HP, paling gampang build lewat GitHub Actions.

## Struktur Project

    plus-client/
    ├── client/     # library utama (HUD, menu, fitur)
    ├── sdk/        # hook dan offset game
    ├── plus-api/   # API plugin Rust
    ├── include/    # plus_api.h untuk C++
    └── examples/   # contoh plugin

## Roadmap
- [ ] Library berhasil ke-load dan menulis log
- [ ] Menu dan HUD tampil di game
- [ ] FPS Display
- [ ] CPS Counter
- [ ] Fullbright
- [ ] Plugin API v1
- [ ] Rilis pertama

## Kontribusi
1. Fork repo ini.
2. Buat branch baru.
3. Commit perubahan, lalu buka Pull Request.

Laporan bug dan ide fitur bisa lewat Issues. Sertakan tipe HP, versi Android, dan versi Minecraft.

## Lisensi
MIT. Lihat file `LICENSE`.

## Disclaimer
Project ini tidak berisi cheat. Tidak berafiliasi dengan Mojang, Microsoft, atau LeviMC. Gunakan dengan risiko sendiri.
