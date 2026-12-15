# Phase 2 — Fondasi inti sistem

## Sasaran
Membangun pustaka inti awal yang dapat diuji tanpa perangkat fisik dan tidak bergantung pada sistem operasi lain saat rancangan kernel mandiri dikembangkan.

## Hasil implementasi
- Paket Rust `inti-nusantara` dengan mode `no_std` di luar pengujian.
- Identitas arsitektur sasaran PC x86-64 dan perangkat ARM64.
- Mesin keadaan inisialisasi yang menolak lompatan tahap.
- Representasi wilayah memori dengan pemeriksaan ukuran kosong, luapan alamat, dan tumpang tindih.
- Pengujian otomatis untuk perilaku tersebut.

## Batasan yang diketahui
Ini adalah fondasi pustaka inti, bukan kernel yang sudah dapat boot. Belum ada pemuat boot, pengaturan tabel halaman CPU, penanganan interupsi, pengelola memori fisik, driver, atau uji pada PC/ponsel nyata. Dukungan ARM64 dan x86-64 pada tahap ini berupa model arsitektur dan pengujian logika bersama, bukan bukti boot di kedua perangkat.

## Kriteria penerimaan
- [x] Struktur paket inti tersedia.
- [x] Kode inti memakai `no_std` di luar pengujian dan melarang blok `unsafe`.
- [x] Alur inisialisasi dan validasi wilayah memori diimplementasikan.
- [x] Pengujian otomatis ditambahkan.
- [ ] Pengujian `cargo test` di GitHub Actions berhasil.
- [ ] Uji boot pada mesin virtual x86-64 dan perangkat ARM64 (dilakukan pada fase boot dan perangkat).

## Perintah pengujian lokal
```sh
cargo test --manifest-path inti/Cargo.toml
```
