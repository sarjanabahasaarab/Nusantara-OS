# Visi dan Prinsip NUSANTARA OS

## Visi
Membangun satu sistem operasi mandiri yang memungkinkan masyarakat menggunakan dan mengembangkan teknologi komputer melalui Bahasa Indonesia.

## Identitas
NUSANTARA OS adalah sistem operasi utama dengan kernel dan layanan sistem sendiri. Windows, macOS, Linux, dan Android bukan basis, host, atau sistem operasi tamu.

## Bahasa utama
Bahasa Indonesia menjadi bahasa utama pada antarmuka, pengaturan, notifikasi, bantuan, dokumentasi, perintah terminal, instruksi administrasi, bahasa pemrograman, perkakas pengembangan, dan pesan galat. Nama standar teknis eksternal dapat dipertahankan bila diperlukan untuk interoperabilitas.

## Kompatibilitas aplikasi
- Aplikasi asli menggunakan format `.NAS`.
- Aplikasi Windows, macOS, Linux, dan Android dijalankan melalui lapisan kompatibilitas aplikasi di ruang pengguna NUSANTARA OS.
- Tidak mem-boot OS lain dan tidak menjadikan OS lain sebagai fondasi.
- Kompatibilitas diuji per API, ABI, format paket, arsitektur prosesor, dan aplikasi.
- Tidak menjanjikan kompatibilitas universal sebelum ada bukti pengujian.

## Target perangkat
- PC x86-64 sebagai target validasi awal.
- ARM64 sebagai target perangkat mobile.
- NUSANTARA OS harus memiliki kernel, layanan, dan dukungan perangkatnya sendiri pada kedua target. Android adalah kategori perangkat sasaran, bukan sistem operasi dasar.

## Prinsip rekayasa
1. Satu fase memiliki keluaran yang terukur.
2. Kode, dokumentasi, dan pengujian harus saling sesuai.
3. Status selesai hanya diberikan jika kriteria penerimaan terpenuhi.
4. Simulasi tidak disamakan dengan pengujian perangkat nyata.
5. Keputusan arsitektur dicatat dan ditinjau sebelum diubah.
