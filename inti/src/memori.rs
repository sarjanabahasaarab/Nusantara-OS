/// Kategori wilayah memori yang dilaporkan pemuat awal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JenisWilayah {
    Tersedia,
    Cadangan,
    Perangkat,
}

/// Rentang memori setengah terbuka: mulai sampai mulai + ukuran.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WilayahMemori {
    mulai: u64,
    ukuran: u64,
    jenis: JenisWilayah,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KesalahanMemori {
    UkuranKosong,
    AlamatMeluap,
}

impl WilayahMemori {
    pub fn baru(
        mulai: u64,
        ukuran: u64,
        jenis: JenisWilayah,
    ) -> Result<Self, KesalahanMemori> {
        if ukuran == 0 {
            return Err(KesalahanMemori::UkuranKosong);
        }
        mulai
            .checked_add(ukuran)
            .ok_or(KesalahanMemori::AlamatMeluap)?;
        Ok(Self { mulai, ukuran, jenis })
    }

    pub const fn mulai(&self) -> u64 {
        self.mulai
    }

    pub const fn ukuran(&self) -> u64 {
        self.ukuran
    }

    pub const fn jenis(&self) -> JenisWilayah {
        self.jenis
    }

    pub const fn akhir(&self) -> u64 {
        self.mulai + self.ukuran
    }

    pub fn bertumpang_tindih(&self, lainnya: &Self) -> bool {
        self.mulai < lainnya.akhir() && lainnya.mulai < self.akhir()
    }
}
