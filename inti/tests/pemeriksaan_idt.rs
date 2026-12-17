use inti_nusantara::idt_x86_64::{
    GerbangIdt, JenisGerbangIdt, KesalahanIdt, TabelIdt,
    JUMLAH_VEKTOR_IDT, JENIS_GERBANG_INTERUPSI, JENIS_GERBANG_PERANGKAP,
};

#[test]
fn descriptor_mempertahankan_alamat_64_bit_dan_format_byte() {
    let alamat = 0x1234_5678_9abc_def0;
    let gerbang = GerbangIdt::baru(alamat, 0x08, 3, 0,
        JenisGerbangIdt::Interupsi).unwrap();
    assert_eq!(gerbang.alamat_penangan(), alamat);
    assert_eq!(gerbang.pemilih_kode(), 0x08);
    assert_eq!(gerbang.indeks_ist(), 3);
    assert!(gerbang.hadir());
    assert_eq!(gerbang.atribut(), 0x8e);
    let b = gerbang.sebagai_bita();
    assert_eq!(u16::from_le_bytes([b[0], b[1]]), 0xdef0);
    assert_eq!(u16::from_le_bytes([b[2], b[3]]), 0x0008);
    assert_eq!(b[4], 3);
    assert_eq!(b[5], 0x8e);
    assert_eq!(u16::from_le_bytes([b[6], b[7]]), 0x9abc);
    assert_eq!(u32::from_le_bytes([b[8], b[9], b[10], b[11]]), 0x1234_5678);
    assert_eq!(&b[12..], &[0, 0, 0, 0]);
}

#[test]
fn descriptor_perangkap_mengatur_tipe_dan_hak_akses() {
    let g = GerbangIdt::baru(0x1000, 0x08, 0, 3,
        JenisGerbangIdt::Perangkap).unwrap();
    assert_eq!(g.atribut(), 0xef);
    assert_eq!(g.atribut() & 0x0f, JENIS_GERBANG_PERANGKAP);
    assert_eq!(JENIS_GERBANG_INTERUPSI, 0x0e);
}

#[test]
fn descriptor_menolak_parameter_tidak_sah() {
    assert_eq!(GerbangIdt::baru(0, 8, 0, 0, JenisGerbangIdt::Interupsi),
        Err(KesalahanIdt::AlamatPenanganKosong));
    assert_eq!(GerbangIdt::baru(1, 0, 0, 0, JenisGerbangIdt::Interupsi),
        Err(KesalahanIdt::PemilihSegmenKosong));
    assert_eq!(GerbangIdt::baru(1, 8, 8, 0, JenisGerbangIdt::Interupsi),
        Err(KesalahanIdt::IndeksIstTidakSah));
    assert_eq!(GerbangIdt::baru(1, 8, 0, 4, JenisGerbangIdt::Interupsi),
        Err(KesalahanIdt::TingkatHakTidakSah));
}

#[test]
fn tabel_mengelola_vektor_dan_menolak_duplikasi() {
    let g = GerbangIdt::baru(0xffff_8000_0000_1000, 8, 0, 0,
        JenisGerbangIdt::Interupsi).unwrap();
    let mut tabel = TabelIdt::baru();
    assert_eq!(tabel.jumlah_terisi(), 0);
    assert_eq!(tabel.daftarkan(14, g), Ok(()));
    assert_eq!(tabel.jumlah_terisi(), 1);
    assert_eq!(tabel.ambil(14).unwrap().alamat_penangan(), 0xffff_8000_0000_1000);
    assert_eq!(tabel.daftarkan(14, g), Err(KesalahanIdt::VektorSudahTerisi));
    assert_eq!(tabel.hapus(14), Ok(()));
    assert_eq!(tabel.jumlah_terisi(), 0);
    assert_eq!(tabel.ambil(14), Err(KesalahanIdt::VektorBelumTerisi));
}

#[test]
fn tabel_menerima_vektor_tertinggi_dan_menolak_batas_di_luar() {
    let g = GerbangIdt::baru(0x2000, 8, 0, 0,
        JenisGerbangIdt::Interupsi).unwrap();
    let mut tabel = TabelIdt::baru();
    assert_eq!(tabel.daftarkan(JUMLAH_VEKTOR_IDT - 1, g), Ok(()));
    assert_eq!(tabel.daftarkan(JUMLAH_VEKTOR_IDT, g),
        Err(KesalahanIdt::VektorDiLuarBatas));
    assert_eq!(tabel.ambil(JUMLAH_VEKTOR_IDT),
        Err(KesalahanIdt::VektorDiLuarBatas));
    assert_eq!(tabel.hapus(JUMLAH_VEKTOR_IDT),
        Err(KesalahanIdt::VektorDiLuarBatas));
}
