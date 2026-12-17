use inti_nusantara::pengecualian_x86_64::{
    merupakan_vektor_pengecualian, pemetaan_vektor, JUMLAH_VEKTOR_PENGECUALIAN,
};

#[test]
fn metadata_vektor_dasar_dan_nama_tersedia() {
    let pembagian = pemetaan_vektor(0).unwrap();
    assert_eq!(pembagian.vektor(), 0);
    assert_eq!(pembagian.nama(), "Kesalahan pembagian");
    assert!(!pembagian.memiliki_kode_kesalahan());
    assert_eq!(pemetaan_vektor(14).unwrap().nama(), "Kegagalan halaman");
}

#[test]
fn vektor_yang_mendorong_kode_kesalahan_ditandai() {
    for vektor in [8, 10, 11, 12, 13, 14, 17, 21, 29, 30] {
        assert!(pemetaan_vektor(vektor).unwrap().memiliki_kode_kesalahan(), "vektor {vektor}");
    }
}

#[test]
fn vektor_dicadangkan_tidak_diberi_metadata() {
    for vektor in [9, 15, 22, 23, 24, 25, 26, 27, 31] {
        assert_eq!(pemetaan_vektor(vektor), None, "vektor {vektor}");
    }
}

#[test]
fn rentang_pengecualian_dibatasi_ke_32_vektor_pertama() {
    assert_eq!(JUMLAH_VEKTOR_PENGECUALIAN, 32);
    assert!(merupakan_vektor_pengecualian(0));
    assert!(merupakan_vektor_pengecualian(31));
    assert!(!merupakan_vektor_pengecualian(32));
    assert!(!merupakan_vektor_pengecualian(255));
    assert_eq!(pemetaan_vektor(255), None);
}
