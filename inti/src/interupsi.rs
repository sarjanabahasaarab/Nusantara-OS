/// Jumlah maksimum nomor interupsi yang disediakan pengarah umum.
/// Cukup untuk vektor PC dan rentang ID interupsi ARM64 yang umum.
pub const JUMLAH_MAKSIMUM_INTERUPSI: usize = 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KesalahanInterupsi {
    NomorDiLuarBatas,
    PengendaliSudahTerdaftar,
    PengendaliBelumTerdaftar,
}

/// Ringkasan konteks yang diteruskan ke pengendali interupsi.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KonteksInterupsi {
    nomor: u16,
    kode_kesalahan: u64,
    alamat_instruksi: u64,
}

impl KonteksInterupsi {
    pub const fn baru(nomor: u16, kode_kesalahan: u64, alamat_instruksi: u64) -> Self {
        Self { nomor, kode_kesalahan, alamat_instruksi }
    }

    pub const fn nomor(&self) -> u16 { self.nomor }
    pub const fn kode_kesalahan(&self) -> u64 { self.kode_kesalahan }
    pub const fn alamat_instruksi(&self) -> u64 { self.alamat_instruksi }

    pub fn atur_alamat_instruksi(&mut self, alamat: u64) {
        self.alamat_instruksi = alamat;
    }
}

type FungsiPengendali = fn(&mut KonteksInterupsi);

/// Tabel pengarah interupsi tanpa alokasi memori dinamis.
/// Ini adalah lapisan logika; pemasangan IDT/GIC dan instruksi CPU
/// akan ditangani oleh pengandar khusus arsitektur pada tahap berikutnya.
pub struct PengarahInterupsi {
    pengendali: [Option<FungsiPengendali>; JUMLAH_MAKSIMUM_INTERUPSI],
    jumlah_terdaftar: usize,
}

impl PengarahInterupsi {
    pub const fn baru() -> Self {
        Self {
            pengendali: [None; JUMLAH_MAKSIMUM_INTERUPSI],
            jumlah_terdaftar: 0,
        }
    }

    pub fn daftarkan(
        &mut self,
        nomor: u16,
        fungsi: FungsiPengendali,
    ) -> Result<(), KesalahanInterupsi> {
        let indeks = nomor as usize;
        if indeks >= JUMLAH_MAKSIMUM_INTERUPSI {
            return Err(KesalahanInterupsi::NomorDiLuarBatas);
        }
        if self.pengendali[indeks].is_some() {
            return Err(KesalahanInterupsi::PengendaliSudahTerdaftar);
        }
        self.pengendali[indeks] = Some(fungsi);
        self.jumlah_terdaftar += 1;
        Ok(())
    }

    pub fn hapus(&mut self, nomor: u16) -> Result<(), KesalahanInterupsi> {
        let indeks = nomor as usize;
        if indeks >= JUMLAH_MAKSIMUM_INTERUPSI {
            return Err(KesalahanInterupsi::NomorDiLuarBatas);
        }
        if self.pengendali[indeks].is_none() {
            return Err(KesalahanInterupsi::PengendaliBelumTerdaftar);
        }
        self.pengendali[indeks] = None;
        self.jumlah_terdaftar -= 1;
        Ok(())
    }

    pub fn teruskan(
        &self,
        konteks: &mut KonteksInterupsi,
    ) -> Result<(), KesalahanInterupsi> {
        let indeks = konteks.nomor as usize;
        if indeks >= JUMLAH_MAKSIMUM_INTERUPSI {
            return Err(KesalahanInterupsi::NomorDiLuarBatas);
        }
        let fungsi = self.pengendali[indeks]
            .ok_or(KesalahanInterupsi::PengendaliBelumTerdaftar)?;
        fungsi(konteks);
        Ok(())
    }

    pub const fn jumlah_terdaftar(&self) -> usize {
        self.jumlah_terdaftar
    }
}

impl Default for PengarahInterupsi {
    fn default() -> Self {
        Self::baru()
    }
}
