# Phase 5 — Dasar pengelolaan interupsi

## Sasaran
Menyediakan pengarah interupsi umum yang dapat menerima pendaftaran pengendali, meneruskan konteks kejadian, dan menghapus pengendali tanpa alokasi memori dinamis.

## Implementasi
- Tabel tetap untuk 1.024 nomor interupsi.
- Pendaftaran dan penghapusan pengendali.
- Validasi nomor, pendaftaran ganda, dan pengendali yang belum tersedia.
- Penerusan konteks berisi nomor kejadian, kode kesalahan, dan alamat instruksi.
- Pengujian untuk nomor terendah, nomor tertinggi, dan batas di luar tabel.

## Batasan
Ini baru pengarah logika umum. Belum memasang IDT pada x86-64, belum mengonfigurasi GIC pada ARM64, belum membuat stub perakitan, belum mengaktifkan interupsi CPU, dan belum diuji dengan perangkat keras nyata. Pengendali perangkat juga belum tersedia.

## Kriteria penerimaan
- [x] Tabel pengarah interupsi tetap dibuat.
- [x] Pendaftaran, penghapusan, dan penerusan konteks dibuat.
- [x] Pemeriksaan batas dan pendaftaran ganda ditambahkan.
- [x] Pengujian GitHub Actions berhasil pada commit lengkap Phase 5.
- [ ] Integrasi pengendali interupsi khusus x86-64 dan ARM64 belum dikerjakan.
