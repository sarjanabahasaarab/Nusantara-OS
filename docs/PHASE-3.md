# Phase 3 — Kontrak serah-terima pemuat awal

## Sasaran
Menetapkan format data yang wajib diserahkan pemuat awal kepada inti NUSANTARA OS sebelum inisialisasi perangkat keras dilanjutkan.

## Implementasi
- Penanda dan versi kontrak serah-terima.
- Identitas arsitektur PC x86-64 atau perangkat ARM64.
- Peta wilayah memori yang dipinjam tanpa alokasi dinamis.
- Validasi penanda, versi, peta kosong, dan wilayah memori yang bertumpang tindih.

## Batasan
Kontrak ini belum merupakan pemuat boot dan belum menghasilkan berkas EFI atau citra boot. Implementasi pemuat UEFI untuk PC dan jalur boot perangkat ARM64 memerlukan tahap terpisah, termasuk pengujian pada mesin virtual dan perangkat nyata.

## Kriteria penerimaan
- [x] Kontrak data pemuat didefinisikan.
- [x] Validasi data serah-terima diimplementasikan.
- [x] Pengujian otomatis untuk data sah dan data rusak ditambahkan.
- [x] Pengujian GitHub Actions berhasil pada commit lengkap Phase 3.
- [ ] Integrasi dengan pemuat boot nyata belum dikerjakan (pekerjaan lanjutan).
