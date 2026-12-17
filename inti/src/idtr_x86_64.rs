//! Representasi aman register IDTR untuk x86-64.
//! Modul ini hanya membentuk operand 10-byte; belum menjalankan instruksi LIDT.

pub const UKURAN_DESCRIPTOR_IDTR: usize = 10;
pub const UKURAN_ENTRI_IDT: usize = 16;
pub const JUMLAH_MAKSIMUM_ENTRI_IDT: usize = 256;
pub const UKURAN_MAKSIMUM_TABEL_IDT: usize = UKURAN_ENTRI_IDT * JUMLAH_MAKSIMUM_ENTRI_IDT;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KesalahanIdtr {
    AlamatTabelKosong,
    UkuranTabelTerlaluKecil,
    UkuranTabelTidakKelipatanEntri,
    UkuranTabelMelebihiBatas,
}

/// Operand pseudo-descriptor IDTR x86-64: limit 16-bit diikuti base 64-bit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeskriptorIdtr {
    batas: u16,
    alamat_dasar: u64,
}

impl DeskriptorIdtr {
    pub fn baru(alamat_dasar: u64, ukuran_tabel: usize) -> Result<Self, KesalahanIdtr> {
        if alamat_dasar == 0 {
            return Err(KesalahanIdtr::AlamatTabelKosong);
        }
        if ukuran_tabel < UKURAN_ENTRI_IDT {
            return Err(KesalahanIdtr::UkuranTabelTerlaluKecil);
        }
        if ukuran_tabel % UKURAN_ENTRI_IDT != 0 {
            return Err(KesalahanIdtr::UkuranTabelTidakKelipatanEntri);
        }
        if ukuran_tabel > UKURAN_MAKSIMUM_TABEL_IDT {
            return Err(KesalahanIdtr::UkuranTabelMelebihiBatas);
        }
        Ok(Self {
            batas: (ukuran_tabel - 1) as u16,
            alamat_dasar,
        })
    }

    pub const fn batas(&self) -> u16 { self.batas }
    pub const fn alamat_dasar(&self) -> u64 { self.alamat_dasar }
    pub const fn ukuran_tabel(&self) -> usize { self.batas as usize + 1 }

    /// Byte operand untuk LIDT pada mode 64-bit, tanpa mengeksekusi instruksi.
    pub const fn sebagai_bita(&self) -> [u8; UKURAN_DESCRIPTOR_IDTR] {
        let b = self.alamat_dasar.to_le_bytes();
        [self.batas as u8, (self.batas >> 8) as u8,
         b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]
    }
}
