# Phase 6 — Operand IDTR x86-64

## Sasaran
Membangun representasi operand register IDTR mode 64-bit yang dapat diuji sebelum instruksi istimewa LIDT diaktifkan pada tahap integrasi perangkat keras.

## Implementasi
- Struktur pseudo-descriptor 10-byte: batas 16-bit dan alamat dasar 64-bit.
- Validasi alamat dasar, ukuran minimum, kelipatan ukuran entri IDT, dan batas maksimum 256 entri.
- Serialisasi byte little-endian sesuai format operand IDTR.
- Pengujian ukuran minimum/maksimum, alamat 64-bit, serialisasi, dan parameter tidak sah.

## Batasan
Modul ini tidak menjalankan LIDT, tidak mengubah status interupsi CPU, tidak membuat stub assembly, dan belum diuji pada mesin/QEMU. Pemasangan IDTR membutuhkan tahap arsitektur khusus dengan pengamanan privilege dan penanganan kegagalan.

## Kriteria penerimaan
- [x] Implementasi operand IDTR 10-byte selesai.
- [x] Semua pengujian IDTR lulus di GitHub Actions pada pemeriksaan CI commit gabungan Phase 6.
- [x] Pengujian pustaka inti yang sudah ada tetap lulus pada pemeriksaan CI commit gabungan Phase 6.
- [ ] Integrasi instruksi LIDT tetap ditunda sampai tersedia target boot dan pengujian QEMU.
