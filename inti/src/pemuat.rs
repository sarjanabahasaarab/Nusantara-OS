use crate::{Arsitektur, WilayahMemori};

/// Penanda tetap untuk mengenali struktur serah-terima pemuat NUSANTARA.
pub const TANDA_PEMUAT: u64 = 0x4E55_5341_4E54_4152;
/// Versi pertama kontrak serah-terima pemuat.
pub const VERSI_PEMUAT: u16 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KesalahanPemuat {
    TandaTidakSah,
    VersiTidakDidukung,
    PetaMemoriKosong,
    PetaMemoriBertumpangTindih,
}

/// Data yang harus diserahkan pemuat awal kepada inti sistem.
/// Daftar wilayah dipinjam; struktur ini tidak mengalokasikan memori.
pub struct InformasiPemuat<'a> {
    tanda: u64,
    versi: u16,
    arsitektur: Arsitektur,
    wilayah: &'a [WilayahMemori],
}

impl<'a> InformasiPemuat<'a> {
    pub const fn baru(
        tanda: u64,
        versi: u16,
        arsitektur: Arsitektur,
        wilayah: &'a [WilayahMemori],
    ) -> Self {
        Self { tanda, versi, arsitektur, wilayah }
    }

    pub const fn arsitektur(&self) -> Arsitektur {
        self.arsitektur
    }

    pub const fn wilayah(&self) -> &'a [WilayahMemori] {
        self.wilayah
    }

    /// Memeriksa kontrak sebelum inti memakai data dari pemuat.
    pub fn validasi(&self) -> Result<(), KesalahanPemuat> {
        if self.tanda != TANDA_PEMUAT {
            return Err(KesalahanPemuat::TandaTidakSah);
        }
        if self.versi != VERSI_PEMUAT {
            return Err(KesalahanPemuat::VersiTidakDidukung);
        }
        if self.wilayah.is_empty() {
            return Err(KesalahanPemuat::PetaMemoriKosong);
        }
        for indeks in 0..self.wilayah.len() {
            for pembanding in (indeks + 1)..self.wilayah.len() {
                if self.wilayah[indeks].bertumpang_tindih(&self.wilayah[pembanding]) {
                    return Err(KesalahanPemuat::PetaMemoriBertumpangTindih);
                }
            }
        }
        Ok(())
    }
}
