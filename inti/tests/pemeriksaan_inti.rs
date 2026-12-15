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
