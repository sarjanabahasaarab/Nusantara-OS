/// Arsitektur perangkat keras yang menjadi sasaran NUSANTARA OS.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Arsitektur {
    PcX86_64,
    PerangkatArm64,
}

/// Urutan tahap inisialisasi inti sistem.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum TahapMulai {
    DayaAktif = 0,
    MemoriSiap = 1,
    PerangkatSiap = 2,
    LayananSiap = 3,
    SistemSiap = 4,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KesalahanTahap {
    UrutanTidakSah,
}

/// Keadaan minimal inti selama proses persiapan sistem.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeadaanInti {
    arsitektur: Arsitektur,
    tahap: TahapMulai,
}

impl KeadaanInti {
    pub const fn baru(arsitektur: Arsitektur) -> Self {
        Self {
            arsitektur,
            tahap: TahapMulai::DayaAktif,
        }
    }

    pub const fn arsitektur(&self) -> Arsitektur {
        self.arsitektur
    }

    pub const fn tahap(&self) -> TahapMulai {
        self.tahap
    }

    /// Memajukan tepat satu tahap; lompatan atau pengulangan ditolak.
    pub fn lanjut_ke(&mut self, tujuan: TahapMulai) -> Result<(), KesalahanTahap> {
        if tujuan as u8 != self.tahap as u8 + 1 {
            return Err(KesalahanTahap::UrutanTidakSah);
        }
        self.tahap = tujuan;
        Ok(())
    }
}
