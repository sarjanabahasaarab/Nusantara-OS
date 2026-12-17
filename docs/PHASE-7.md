# Phase 7 — Pemetaan pengecualian CPU x86-64

## Sasaran
Menyediakan metadata terpusat untuk vektor pengecualian CPU x86-64 agar tahap pembentukan gerbang dan penanganan trap berikutnya memakai definisi yang konsisten.

## Implementasi
- Pemetaan rentang vektor 0–31.
- Nama deskriptif untuk pengecualian yang ditetapkan arsitektur.
- Penanda apakah pengecualian mendorong kode kesalahan ke tumpukan.
- Vektor yang dicadangkan dikembalikan sebagai tidak tersedia, bukan diberi nama rekaan.
- Pengujian metadata, vektor berkode kesalahan, vektor cadangan, dan batas rentang.

## Catatan arsitektur
Sebagian rincian vektor 20, 21, 28, 29, dan 30 bergantung pada fitur CPU/vendor. Metadata ini adalah katalog dasar, bukan jaminan bahwa seluruh fitur tersedia pada setiap prosesor. Kode kesalahan tetap harus ditafsirkan menurut jenis pengecualian.

## Batasan
Belum membuat stub assembly, belum menyimpan register CPU, belum menghubungkan handler ke IDT, dan belum mengaktifkan interupsi atau diuji di QEMU/perangkat keras.

## Kriteria penerimaan
- [ ] Metadata vektor 0–31 tersedia dan konsisten.
- [ ] Vektor cadangan tidak diperlakukan sebagai pengecualian bernama.
- [ ] Semua pengujian baru dan pengujian inti lulus di GitHub Actions.
- [ ] Integrasi handler dan stub assembly ditunda sampai tahap berikutnya.
