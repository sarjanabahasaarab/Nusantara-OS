# Phase 8 — Bingkai pengecualian x86-64

## Sasaran
Menetapkan tata letak data yang stabil untuk konteks pengecualian x86-64 sebelum stub assembly dan pemanggilan handler diimplementasikan.

## Implementasi
- Tipe `#[repr(C)]` dengan 15 register umum.
- Slot seragam untuk vektor, kode kesalahan, RIP, CS, RFLAGS, RSP, dan SS.
- Ukuran dan alignment diuji agar kontrak ABI tidak berubah tanpa disadari.
- Stub masa depan wajib menyisipkan slot kode kesalahan nol untuk vektor yang tidak mendorong kode kesalahan, serta menormalkan RSP/SS.

## Batasan
Tipe ini belum dibentuk oleh assembly, belum terhubung ke IDT atau `PengarahInterupsi`, dan belum memvalidasi frame yang berasal dari CPU. Tidak ada akses perangkat keras atau operasi `unsafe` pada tahap ini.

## Kriteria penerimaan
- [ ] Tata letak C dan ukuran 176 byte diuji.
- [ ] Register umum dan metadata CPU diuji.
- [ ] Slot kode kesalahan seragam diuji.
- [ ] Seluruh pengujian pustaka inti lulus di GitHub Actions.
- [ ] Integrasi stub assembly dan pengujian QEMU tetap menjadi tahap terpisah.
