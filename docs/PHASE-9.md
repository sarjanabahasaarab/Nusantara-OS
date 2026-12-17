# Phase 9 — Penghubung bingkai dan pengarah interupsi

## Sasaran
Menyediakan konversi teruji dari bingkai pengecualian x86-64 ke konteks interupsi umum NUSANTARA OS.

## Implementasi
- Mengambil nomor vektor, kode kesalahan, dan alamat instruksi dari bingkai.
- Memastikan nomor vektor dapat direpresentasikan sebagai `u16` dan berada dalam kapasitas pengarah (0–1023).
- Menolak nomor di luar batas sebelum konteks dapat diteruskan ke pengarah.
- Menguji konversi, nilai metadata, independensi konteks, dan penolakan batas.

## Batasan
Konversi ini tidak menjalankan `PengarahInterupsi::teruskan`, tidak memanggil handler, tidak membangun bingkai dari register nyata, dan tidak menghubungkan IDT. Stub assembly, sinkronisasi, serta pengujian QEMU tetap ditunda.

## Kriteria penerimaan
- [ ] Konversi bingkai ke konteks umum bekerja.
- [ ] Vektor di luar kapasitas ditolak.
- [ ] Seluruh pengujian inti lulus di GitHub Actions.
- [ ] Tidak ada aktivasi perangkat keras atau operasi `unsafe`.
