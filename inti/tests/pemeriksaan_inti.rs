use inti_nusantara::{
    Arsitektur, JenisWilayah, KeadaanInti, TahapMulai, WilayahMemori,
};
use inti_nusantara::keadaan::KesalahanTahap;
use inti_nusantara::memori::KesalahanMemori;

#[test]
fn mendukung_kedua_arsitektur_tujuan() {
    assert_eq!(KeadaanInti::baru(Arsitektur::PcX86_64).arsitektur(), Arsitektur::PcX86_64);
    assert_eq!(KeadaanInti::baru(Arsitektur::PerangkatArm64).arsitektur(), Arsitektur::PerangkatArm64);
}

#[test]
fn tahap_harus_berurutan() {
    let mut inti = KeadaanInti::baru(Arsitektur::PcX86_64);
    assert_eq!(inti.lanjut_ke(TahapMulai::MemoriSiap), Ok(()));
    assert_eq!(inti.tahap(), TahapMulai::MemoriSiap);
    assert_eq!(inti.lanjut_ke(TahapMulai::SistemSiap), Err(KesalahanTahap::UrutanTidakSah));
    assert_eq!(inti.lanjut_ke(TahapMulai::MemoriSiap), Err(KesalahanTahap::UrutanTidakSah));
}

#[test]
fn wilayah_memori_valid_dan_batasnya_tepat() {
    let wilayah = WilayahMemori::baru(0x1000, 0x2000, JenisWilayah::Tersedia).unwrap();
    assert_eq!(wilayah.akhir(), 0x3000);
    assert_eq!(wilayah.ukuran(), 0x2000);
}

#[test]
fn menolak_wilayah_kosong_dan_alamat_meluap() {
    assert_eq!(WilayahMemori::baru(0, 0, JenisWilayah::Tersedia), Err(KesalahanMemori::UkuranKosong));
    assert_eq!(WilayahMemori::baru(u64::MAX - 3, 8, JenisWilayah::Cadangan), Err(KesalahanMemori::AlamatMeluap));
}

#[test]
fn mendeteksi_tumpang_tindih() {
    let a = WilayahMemori::baru(0x1000, 0x1000, JenisWilayah::Tersedia).unwrap();
    let b = WilayahMemori::baru(0x1800, 0x1000, JenisWilayah::Cadangan).unwrap();
    let c = WilayahMemori::baru(0x2000, 0x1000, JenisWilayah::Perangkat).unwrap();
    assert!(a.bertumpang_tindih(&b));
    assert!(!a.bertumpang_tindih(&c));
}

#[test]
fn menerima_informasi_pemuat_yang_sah() {
    use inti_nusantara::{InformasiPemuat, TANDA_PEMUAT, VERSI_PEMUAT};
    let wilayah = [WilayahMemori::baru(0x1000, 0x1000, JenisWilayah::Tersedia).unwrap()];
    let info = InformasiPemuat::baru(TANDA_PEMUAT, VERSI_PEMUAT, Arsitektur::PcX86_64, &wilayah);
    assert_eq!(info.validasi(), Ok(()));
    assert_eq!(info.arsitektur(), Arsitektur::PcX86_64);
}

#[test]
fn menolak_tanda_versi_dan_peta_pemuat_yang_tidak_sah() {
    use inti_nusantara::{InformasiPemuat, KesalahanPemuat, TANDA_PEMUAT, VERSI_PEMUAT};
    let kosong = [];
    let info_tanda = InformasiPemuat::baru(0, VERSI_PEMUAT, Arsitektur::PcX86_64, &kosong);
    assert_eq!(info_tanda.validasi(), Err(KesalahanPemuat::TandaTidakSah));
    let info_versi = InformasiPemuat::baru(TANDA_PEMUAT, 99, Arsitektur::PcX86_64, &kosong);
    assert_eq!(info_versi.validasi(), Err(KesalahanPemuat::VersiTidakDidukung));
    let info_kosong = InformasiPemuat::baru(TANDA_PEMUAT, VERSI_PEMUAT, Arsitektur::PcX86_64, &kosong);
    assert_eq!(info_kosong.validasi(), Err(KesalahanPemuat::PetaMemoriKosong));
}

#[test]
fn menolak_peta_memori_pemuat_yang_saling_tumpang_tindih() {
    use inti_nusantara::{InformasiPemuat, KesalahanPemuat, TANDA_PEMUAT, VERSI_PEMUAT};
    let wilayah = [
        WilayahMemori::baru(0x1000, 0x2000, JenisWilayah::Tersedia).unwrap(),
        WilayahMemori::baru(0x2000, 0x1000, JenisWilayah::Cadangan).unwrap(),
    ];
    let info = InformasiPemuat::baru(TANDA_PEMUAT, VERSI_PEMUAT, Arsitektur::PerangkatArm64, &wilayah);
    assert_eq!(info.validasi(), Err(KesalahanPemuat::PetaMemoriBertumpangTindih));
}

#[test]
fn alokasi_bingkai_berurutan_sampai_habis() {
    use inti_nusantara::{KesalahanBingkai, PengelolaBingkai, UKURAN_BINGKAI};
    let mut peta = [0u64; 1];
    let mut pengelola = PengelolaBingkai::baru(0x1000, UKURAN_BINGKAI * 3, &mut peta).unwrap();
    assert_eq!(pengelola.jumlah_tersedia(), 3);
    assert_eq!(pengelola.alokasikan(), Ok(0x1000));
    assert_eq!(pengelola.alokasikan(), Ok(0x2000));
    assert_eq!(pengelola.alokasikan(), Ok(0x3000));
    assert_eq!(pengelola.alokasikan(), Err(KesalahanBingkai::MemoriHabis));
    assert_eq!(pengelola.jumlah_terpakai(), 3);
}

#[test]
fn bingkai_yang_dilepas_dapat_digunakan_kembali() {
    use inti_nusantara::{PengelolaBingkai, UKURAN_BINGKAI};
    let mut peta = [0u64; 1];
    let mut pengelola = PengelolaBingkai::baru(0x8000, UKURAN_BINGKAI * 2, &mut peta).unwrap();
    assert_eq!(pengelola.alokasikan(), Ok(0x8000));
    assert_eq!(pengelola.alokasikan(), Ok(0x9000));
    assert_eq!(pengelola.lepaskan(0x8000), Ok(()));
    assert_eq!(pengelola.jumlah_tersedia(), 1);
    assert_eq!(pengelola.alokasikan(), Ok(0x8000));
}

#[test]
fn menolak_pelepasan_bingkai_yang_tidak_sah() {
    use inti_nusantara::{KesalahanBingkai, PengelolaBingkai, UKURAN_BINGKAI};
    let mut peta = [0u64; 1];
    let mut pengelola = PengelolaBingkai::baru(0x10000, UKURAN_BINGKAI * 2, &mut peta).unwrap();
    assert_eq!(pengelola.lepaskan(0x10001), Err(KesalahanBingkai::AlamatTidakSelaras));
    assert_eq!(pengelola.lepaskan(0x0f000), Err(KesalahanBingkai::AlamatDiLuarWilayah));
    assert_eq!(pengelola.lepaskan(0x12000), Err(KesalahanBingkai::AlamatDiLuarWilayah));
    assert_eq!(pengelola.lepaskan(0x10000), Err(KesalahanBingkai::BingkaiSudahBebas));
    let alamat = pengelola.alokasikan().unwrap();
    assert_eq!(pengelola.lepaskan(alamat), Ok(()));
    assert_eq!(pengelola.lepaskan(alamat), Err(KesalahanBingkai::BingkaiSudahBebas));
}

#[test]
fn menolak_wilayah_dan_peta_bit_yang_tidak_memadai() {
    use inti_nusantara::{KesalahanBingkai, PengelolaBingkai, UKURAN_BINGKAI};
    let mut peta = [0u64; 1];
    assert!(matches!(
        PengelolaBingkai::baru(0x1001, UKURAN_BINGKAI, &mut peta),
        Err(KesalahanBingkai::DasarTidakSelaras)
    ));
    assert!(matches!(
        PengelolaBingkai::baru(0x1000, UKURAN_BINGKAI + 1, &mut peta),
        Err(KesalahanBingkai::UkuranTidakSelaras)
    ));
    assert!(matches!(
        PengelolaBingkai::baru(0x1000, 0, &mut peta),
        Err(KesalahanBingkai::WilayahKosong)
    ));
    assert!(matches!(
        PengelolaBingkai::baru(0x1000, UKURAN_BINGKAI * 65, &mut peta),
        Err(KesalahanBingkai::PetaBitTidakCukup)
    ));
}

fn pengendali_uji(konteks: &mut inti_nusantara::KonteksInterupsi) {
    konteks.atur_alamat_instruksi(konteks.alamat_instruksi() + 4);
}

#[test]
fn pengarah_interupsi_meneruskan_ke_pengendali_terdaftar() {
    use inti_nusantara::{KonteksInterupsi, PengarahInterupsi};
    let mut pengarah = PengarahInterupsi::baru();
    assert_eq!(pengarah.daftarkan(32, pengendali_uji), Ok(()));
    assert_eq!(pengarah.jumlah_terdaftar(), 1);
    let mut konteks = KonteksInterupsi::baru(32, 0, 0x1000);
    assert_eq!(pengarah.teruskan(&mut konteks), Ok(()));
    assert_eq!(konteks.alamat_instruksi(), 0x1004);
}

#[test]
fn pengarah_interupsi_menolak_nomor_di_luar_batas() {
    use inti_nusantara::{KesalahanInterupsi, KonteksInterupsi, PengarahInterupsi, JUMLAH_MAKSIMUM_INTERUPSI};
    let mut pengarah = PengarahInterupsi::baru();
    assert_eq!(
        pengarah.daftarkan(JUMLAH_MAKSIMUM_INTERUPSI as u16, pengendali_uji),
        Err(KesalahanInterupsi::NomorDiLuarBatas)
    );
    let mut konteks = KonteksInterupsi::baru(JUMLAH_MAKSIMUM_INTERUPSI as u16, 0, 0);
    assert_eq!(
        pengarah.teruskan(&mut konteks),
        Err(KesalahanInterupsi::NomorDiLuarBatas)
    );
}

#[test]
fn pengarah_interupsi_menolak_pendaftaran_ganda_dan_penghapusan_tidak_sah() {
    use inti_nusantara::{KesalahanInterupsi, PengarahInterupsi};
    let mut pengarah = PengarahInterupsi::baru();
    assert_eq!(pengarah.hapus(7), Err(KesalahanInterupsi::PengendaliBelumTerdaftar));
    assert_eq!(pengarah.daftarkan(7, pengendali_uji), Ok(()));
    assert_eq!(
        pengarah.daftarkan(7, pengendali_uji),
        Err(KesalahanInterupsi::PengendaliSudahTerdaftar)
    );
    assert_eq!(pengarah.hapus(7), Ok(()));
    assert_eq!(pengarah.jumlah_terdaftar(), 0);
    assert_eq!(
        pengarah.hapus(7),
        Err(KesalahanInterupsi::PengendaliBelumTerdaftar)
    );
}

#[test]
fn pengarah_interupsi_menerima_nomor_tertinggi_yang_valid() {
    use inti_nusantara::{KonteksInterupsi, PengarahInterupsi, JUMLAH_MAKSIMUM_INTERUPSI};
    let nomor = (JUMLAH_MAKSIMUM_INTERUPSI - 1) as u16;
    let mut pengarah = PengarahInterupsi::baru();
    assert_eq!(pengarah.daftarkan(nomor, pengendali_uji), Ok(()));
    let mut konteks = KonteksInterupsi::baru(nomor, 0, 100);
    assert_eq!(pengarah.teruskan(&mut konteks), Ok(()));
    assert_eq!(konteks.alamat_instruksi(), 104);
}
