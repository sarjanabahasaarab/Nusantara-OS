//! Representasi aman gerbang dan tabel IDT untuk x86-64.
//! Modul ini hanya membangun data descriptor; belum memuat IDTR atau
//! mengaktifkan interupsi CPU. Operasi perangkat keras memerlukan tahap terpisah.

pub const JUMLAH_VEKTOR_IDT: usize = 256;
pub const JENIS_GERBANG_INTERUPSI: u8 = 0x0E;
pub const JENIS_GERBANG_PERANGKAP: u8 = 0x0F;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JenisGerbangIdt { Interupsi, Perangkap }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KesalahanIdt {
    AlamatPenanganKosong, PemilihSegmenKosong, IndeksIstTidakSah,
    TingkatHakTidakSah, VektorDiLuarBatas, VektorSudahTerisi, VektorBelumTerisi,
}

/// Descriptor IDT 16-byte. Disimpan sebagai field biasa agar tidak memerlukan akses packed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GerbangIdt {
    alamat_bawah: u16, pemilih_kode: u16, ist: u8, atribut: u8,
    alamat_tengah: u16, alamat_atas: u32,
}

impl GerbangIdt {
    pub fn baru(alamat: u64, pemilih: u16, ist: u8, tingkat_hak: u8,
        jenis: JenisGerbangIdt) -> Result<Self, KesalahanIdt> {
        if alamat == 0 { return Err(KesalahanIdt::AlamatPenanganKosong); }
        if pemilih == 0 { return Err(KesalahanIdt::PemilihSegmenKosong); }
        if ist > 7 { return Err(KesalahanIdt::IndeksIstTidakSah); }
        if tingkat_hak > 3 { return Err(KesalahanIdt::TingkatHakTidakSah); }
        let tipe = match jenis {
            JenisGerbangIdt::Interupsi => JENIS_GERBANG_INTERUPSI,
            JenisGerbangIdt::Perangkap => JENIS_GERBANG_PERANGKAP,
        };
        Ok(Self {
            alamat_bawah: alamat as u16, pemilih_kode: pemilih, ist,
            atribut: 0x80 | (tingkat_hak << 5) | tipe,
            alamat_tengah: (alamat >> 16) as u16,
            alamat_atas: (alamat >> 32) as u32,
        })
    }
    pub const fn alamat_penangan(&self) -> u64 {
        self.alamat_bawah as u64 | ((self.alamat_tengah as u64) << 16)
            | ((self.alamat_atas as u64) << 32)
    }
    pub const fn pemilih_kode(&self) -> u16 { self.pemilih_kode }
    pub const fn indeks_ist(&self) -> u8 { self.ist }
    pub const fn atribut(&self) -> u8 { self.atribut }
    pub const fn hadir(&self) -> bool { self.atribut & 0x80 != 0 }
    /// Susunan byte descriptor sesuai format IDT x86-64.
    pub const fn sebagai_bita(&self) -> [u8; 16] {
        [self.alamat_bawah as u8, (self.alamat_bawah >> 8) as u8,
         self.pemilih_kode as u8, (self.pemilih_kode >> 8) as u8,
         self.ist, self.atribut, self.alamat_tengah as u8,
         (self.alamat_tengah >> 8) as u8, self.alamat_atas as u8,
         (self.alamat_atas >> 8) as u8, (self.alamat_atas >> 16) as u8,
         (self.alamat_atas >> 24) as u8, 0, 0, 0, 0]
    }
}

/// Tabel logis 256 vektor; belum dipasang ke register IDTR CPU.
pub struct TabelIdt {
    gerbang: [Option<GerbangIdt>; JUMLAH_VEKTOR_IDT],
    jumlah_terisi: usize,
}
impl TabelIdt {
    pub const fn baru() -> Self {
        Self { gerbang: [None; JUMLAH_VEKTOR_IDT], jumlah_terisi: 0 }
    }
    pub fn daftarkan(&mut self, vektor: usize, gerbang: GerbangIdt)
        -> Result<(), KesalahanIdt> {
        if vektor >= JUMLAH_VEKTOR_IDT { return Err(KesalahanIdt::VektorDiLuarBatas); }
        if self.gerbang[vektor].is_some() { return Err(KesalahanIdt::VektorSudahTerisi); }
        self.gerbang[vektor] = Some(gerbang);
        self.jumlah_terisi += 1;
        Ok(())
    }
    pub fn hapus(&mut self, vektor: usize) -> Result<(), KesalahanIdt> {
        if vektor >= JUMLAH_VEKTOR_IDT { return Err(KesalahanIdt::VektorDiLuarBatas); }
        if self.gerbang[vektor].is_none() { return Err(KesalahanIdt::VektorBelumTerisi); }
        self.gerbang[vektor] = None;
        self.jumlah_terisi -= 1;
        Ok(())
    }
    pub fn ambil(&self, vektor: usize) -> Result<&GerbangIdt, KesalahanIdt> {
        if vektor >= JUMLAH_VEKTOR_IDT { return Err(KesalahanIdt::VektorDiLuarBatas); }
        self.gerbang[vektor].as_ref().ok_or(KesalahanIdt::VektorBelumTerisi)
    }
    pub const fn jumlah_terisi(&self) -> usize { self.jumlah_terisi }
}
impl Default for TabelIdt { fn default() -> Self { Self::baru() } }
