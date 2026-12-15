# Arsitektur Sasaran

## Lapisan sistem
1. Perangkat keras dan firmware
2. Kernel NUSANTARA: penjadwalan, memori, proses, interupsi, IPC, keamanan inti
3. Abstraksi perangkat dan driver
4. Layanan sistem: penyimpanan, jaringan, audio, grafis, identitas, izin
5. Lingkungan grafis dan desktop NUSANTARA
6. Runtime aplikasi asli dan format `.NAS`
7. Lapisan kompatibilitas aplikasi
8. Aplikasi dan perkakas pengembangan

## Batas kompatibilitas
Lapisan kompatibilitas adalah komponen aplikasi/ruang pengguna di atas layanan NUSANTARA. Lapisan ini tidak mengganti kernel NUSANTARA dan tidak mem-boot OS lain sebagai sistem operasi tamu.

## Keluarga kompatibilitas
- Windows: format PE, ABI, API, layanan, dan dependensi aplikasi.
- Linux: format ELF, ABI, panggilan sistem/API ruang pengguna, serta dependensi.
- macOS: format Mach-O, ABI/API dan kerangka kerja yang relevan; dukungan dibatasi lisensi, ketersediaan antarmuka, dan ketergantungan perangkat.
- Android: format APK, runtime, API kerangka kerja, layanan aplikasi, dan model izin. Targetnya menjalankan aplikasi Android secara terintegrasi, bukan emulator Android penuh atau boot OS Android.

## Target perangkat
PC x86-64 menjadi target validasi awal kernel. ARM64 menjadi target arsitektur perangkat mobile. Dukungan perangkat nyata memerlukan inventaris perangkat, dokumentasi firmware, driver, dan pengujian fisik.
