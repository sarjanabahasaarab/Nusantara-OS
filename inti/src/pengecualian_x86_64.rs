//! Pemetaan metadata pengecualian arsitektur x86-64.
//! Tidak memasang gerbang IDT dan tidak menangani pengecualian perangkat keras.

pub const JUMLAH_VEKTOR_PENGECUALIAN: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PengecualianCpu {
    vektor: u8,
    nama: &'static str,
    memiliki_kode_kesalahan: bool,
}

impl PengecualianCpu {
    const fn baru(vektor: u8, nama: &'static str, memiliki_kode_kesalahan: bool) -> Self {
        Self { vektor, nama, memiliki_kode_kesalahan }
    }
    pub const fn vektor(&self) -> u8 { self.vektor }
    pub const fn nama(&self) -> &'static str { self.nama }
    pub const fn memiliki_kode_kesalahan(&self) -> bool { self.memiliki_kode_kesalahan }
}

const PEMETAAN: [Option<PengecualianCpu>; JUMLAH_VEKTOR_PENGECUALIAN] = [
    Some(PengecualianCpu::baru(0, "Kesalahan pembagian", false)),
    Some(PengecualianCpu::baru(1, "Pengecualian debug", false)),
    Some(PengecualianCpu::baru(2, "Interupsi tak-tertunda", false)),
    Some(PengecualianCpu::baru(3, "Titik henti", false)),
    Some(PengecualianCpu::baru(4, "Luapan", false)),
    Some(PengecualianCpu::baru(5, "Rentang di luar batas", false)),
    Some(PengecualianCpu::baru(6, "Kode instruksi tidak sah", false)),
    Some(PengecualianCpu::baru(7, "Perangkat tidak tersedia", false)),
    Some(PengecualianCpu::baru(8, "Kegagalan ganda", true)),
    None,
    Some(PengecualianCpu::baru(10, "Segmen tugas tidak sah", true)),
    Some(PengecualianCpu::baru(11, "Segmen tidak hadir", true)),
    Some(PengecualianCpu::baru(12, "Kegagalan segmen tumpukan", true)),
    Some(PengecualianCpu::baru(13, "Pelanggaran perlindungan umum", true)),
    Some(PengecualianCpu::baru(14, "Kegagalan halaman", true)),
    None,
    Some(PengecualianCpu::baru(16, "Kesalahan titik mengambang x87", false)),
    Some(PengecualianCpu::baru(17, "Pemeriksaan keselarasan", true)),
    Some(PengecualianCpu::baru(18, "Pemeriksaan mesin", false)),
    Some(PengecualianCpu::baru(19, "Kesalahan SIMD", false)),
    Some(PengecualianCpu::baru(20, "Pengecualian virtualisasi", false)),
    Some(PengecualianCpu::baru(21, "Perlindungan alur kontrol", true)),
    None,
    None,
    None,
    None,
    None,
    None,
    Some(PengecualianCpu::baru(28, "Injeksi hipervisor", false)),
    Some(PengecualianCpu::baru(29, "Komunikasi mesin virtual", true)),
    Some(PengecualianCpu::baru(30, "Pengecualian keamanan", true)),
    None,
];

/// Mengambil metadata vektor pengecualian CPU 0–31; None berarti dicadangkan.
pub fn pemetaan_vektor(vektor: u8) -> Option<&'static PengecualianCpu> {
    PEMETAAN.get(vektor as usize).and_then(Option::as_ref)
}

/// Menyatakan apakah vektor berada pada rentang pengecualian CPU.
pub const fn merupakan_vektor_pengecualian(vektor: u8) -> bool {
    (vektor as usize) < JUMLAH_VEKTOR_PENGECUALIAN
}
