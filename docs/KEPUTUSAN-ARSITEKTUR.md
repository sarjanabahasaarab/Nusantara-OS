# Catatan Keputusan Arsitektur

## KPA-001: Satu sistem operasi mandiri
NUSANTARA OS memiliki kernel dan layanan sistem sendiri. Sistem operasi lain bukan basis, host, atau guest OS.

## KPA-002: Kompatibilitas berada pada lapisan aplikasi
Dukungan Windows, macOS, Linux, dan Android diimplementasikan sebagai runtime/lapisan kompatibilitas aplikasi di atas NUSANTARA OS. Setiap format memerlukan implementasi dan pengujian tersendiri.

## KPA-003: Bahasa Indonesia sebagai bahasa utama
Antarmuka, perintah, dokumentasi, bahasa pemrograman, perkakas, dan pesan sistem dirancang dalam Bahasa Indonesia. Nama standar teknis eksternal boleh dipertahankan bila diperlukan untuk interoperabilitas.

## KPA-004: Dua kelompok arsitektur perangkat
PC x86-64 menjadi target validasi awal; ARM64 menjadi target perangkat mobile. Keduanya menjalankan NUSANTARA OS, bukan OS berbeda.
