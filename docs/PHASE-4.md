# Phase 4 — Pengelolaan bingkai memori fisik

## Sasaran
Membangun pengelola halaman memori fisik dasar untuk dipakai kernel mandiri. Ukuran bingkai awal ditetapkan 4 KiB.

## Implementasi
- Peta bit tanpa alokasi dinamis: bit 1 berarti terpakai dan bit 0 berarti tersedia.
- Alokasi bingkai tersedia secara berurutan.
- Pelepasan bingkai dan penggunaan kembali alamat yang sudah dilepas.
- Pemeriksaan keselarasan alamat, batas wilayah, pelepasan ganda, dan kehabisan memori.
- Pemeriksaan kecukupan ukuran peta bit.

## Batasan
Pengelola ini masih bekerja pada wilayah memori yang diberikan pemanggil. Belum terhubung ke peta memori perangkat nyata, pemetaan halaman virtual, tabel halaman CPU, DMA, atau pemuat boot.

## Kriteria penerimaan
- [x] Pengelola bingkai 4 KiB diimplementasikan.
- [x] Alokasi, pelepasan, dan penggunaan kembali bingkai diimplementasikan.
- [x] Pemeriksaan kondisi batas dan kesalahan ditambahkan.
- [x] Pengujian GitHub Actions berhasil pada commit lengkap Phase 4.
- [ ] Integrasi ke pengelola memori kernel nyata belum dikerjakan.
