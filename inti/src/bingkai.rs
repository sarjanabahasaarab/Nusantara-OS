/// Ukuran satu bingkai halaman fisik: 4 KiB.
pub const UKURAN_BINGKAI: u64 = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KesalahanBingkai {
    DasarTidakSelaras,
    UkuranTidakSelaras,
    WilayahKosong,
    PetaBitTidakCukup,
    AlamatTidakSelaras,
    AlamatDiLuarWilayah,
    BingkaiSudahBebas,
    MemoriHabis,
}

/// Pengelola bingkai halaman fisik menggunakan peta bit dari pemanggil.
/// Bit 1 berarti terpakai; bit 0 berarti tersedia.
pub struct PengelolaBingkai<'a> {
    dasar: u64,
    jumlah: u64,
    terpakai: u64,
    peta: &'a mut [u64],
}

impl<'a> PengelolaBingkai<'a> {
    pub fn baru(
        dasar: u64,
        ukuran: u64,
        peta: &'a mut [u64],
    ) -> Result<Self, KesalahanBingkai> {
        if dasar % UKURAN_BINGKAI != 0 {
            return Err(KesalahanBingkai::DasarTidakSelaras);
        }
        if ukuran % UKURAN_BINGKAI != 0 {
            return Err(KesalahanBingkai::UkuranTidakSelaras);
        }
        if ukuran == 0 {
            return Err(KesalahanBingkai::WilayahKosong);
        }
        dasar.checked_add(ukuran).ok_or(KesalahanBingkai::WilayahKosong)?;
        let jumlah = ukuran / UKURAN_BINGKAI;
        let kata_dibutuhkan = jumlah.div_ceil(64) as usize;
        if peta.len() < kata_dibutuhkan {
            return Err(KesalahanBingkai::PetaBitTidakCukup);
        }

        for kata in peta.iter_mut() {
            *kata = u64::MAX;
        }
        for indeks in 0..jumlah {
            let kata = (indeks / 64) as usize;
            let bit = indeks % 64;
            peta[kata] &= !(1u64 << bit);
        }

        Ok(Self { dasar, jumlah, terpakai: 0, peta })
    }

    /// Mengambil alamat bingkai pertama yang tersedia.
    pub fn alokasikan(&mut self) -> Result<u64, KesalahanBingkai> {
        for indeks in 0..self.jumlah {
            let kata = (indeks / 64) as usize;
            let bit = indeks % 64;
            let tanda = 1u64 << bit;
            if self.peta[kata] & tanda == 0 {
                self.peta[kata] |= tanda;
                self.terpakai += 1;
                return Ok(self.dasar + indeks * UKURAN_BINGKAI);
            }
        }
        Err(KesalahanBingkai::MemoriHabis)
    }

    /// Mengembalikan bingkai yang sebelumnya dialokasikan.
    pub fn lepaskan(&mut self, alamat: u64) -> Result<(), KesalahanBingkai> {
        if alamat % UKURAN_BINGKAI != 0 {
            return Err(KesalahanBingkai::AlamatTidakSelaras);
        }
        if alamat < self.dasar {
            return Err(KesalahanBingkai::AlamatDiLuarWilayah);
        }
        let selisih = alamat - self.dasar;
        let indeks = selisih / UKURAN_BINGKAI;
        if indeks >= self.jumlah {
            return Err(KesalahanBingkai::AlamatDiLuarWilayah);
        }
        let kata = (indeks / 64) as usize;
        let bit = indeks % 64;
        let tanda = 1u64 << bit;
        if self.peta[kata] & tanda == 0 {
            return Err(KesalahanBingkai::BingkaiSudahBebas);
        }
        self.peta[kata] &= !tanda;
        self.terpakai -= 1;
        Ok(())
    }

    pub const fn jumlah_bingkai(&self) -> u64 {
        self.jumlah
    }

    pub const fn jumlah_terpakai(&self) -> u64 {
        self.terpakai
    }

    pub const fn jumlah_tersedia(&self) -> u64 {
        self.jumlah - self.terpakai
    }
}
