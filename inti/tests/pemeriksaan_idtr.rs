use inti_nusantara::idtr_x86_64::{
    DeskriptorIdtr, KesalahanIdtr, JUMLAH_MAKSIMUM_ENTRI_IDT,
    UKURAN_DESCRIPTOR_IDTR, UKURAN_ENTRI_IDT, UKURAN_MAKSIMUM_TABEL_IDT,
};

#[test]
fn operand_idtr_menyimpan_batas_dan_alamat_64_bit() {
    let alamat = 0xffff_8000_1234_5000;
    let ukuran = 256 * UKURAN_ENTRI_IDT;
    let idtr = DeskriptorIdtr::baru(alamat, ukuran).unwrap();
    assert_eq!(idtr.alamat_dasar(), alamat);
    assert_eq!(idtr.ukuran_tabel(), ukuran);
    assert_eq!(idtr.batas(), (ukuran - 1) as u16);
    let b = idtr.sebagai_bita();
    assert_eq!(b.len(), UKURAN_DESCRIPTOR_IDTR);
    assert_eq!(u16::from_le_bytes([b[0], b[1]]), 4095);
    assert_eq!(u64::from_le_bytes([b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9]]), alamat);
}

#[test]
fn operand_idtr_menerima_satu_entri_minimum() {
    let idtr = DeskriptorIdtr::baru(0x1000, UKURAN_ENTRI_IDT).unwrap();
    assert_eq!(idtr.batas(), 15);
    assert_eq!(idtr.ukuran_tabel(), UKURAN_ENTRI_IDT);
}

#[test]
fn operand_idtr_menolak_alamat_dan_ukuran_tidak_sah() {
    assert_eq!(DeskriptorIdtr::baru(0, 16), Err(KesalahanIdtr::AlamatTabelKosong));
    assert_eq!(DeskriptorIdtr::baru(0x1000, 0), Err(KesalahanIdtr::UkuranTabelTerlaluKecil));
    assert_eq!(DeskriptorIdtr::baru(0x1000, 17), Err(KesalahanIdtr::UkuranTabelTidakKelipatanEntri));
    assert_eq!(DeskriptorIdtr::baru(0x1000, UKURAN_MAKSIMUM_TABEL_IDT + 16), Err(KesalahanIdtr::UkuranTabelMelebihiBatas));
}

#[test]
fn batas_maksimum_mewakili_256_gerbang() {
    let idtr = DeskriptorIdtr::baru(0x8000, UKURAN_MAKSIMUM_TABEL_IDT).unwrap();
    assert_eq!(idtr.batas(), 4095);
    assert_eq!(idtr.ukuran_tabel(), JUMLAH_MAKSIMUM_ENTRI_IDT * UKURAN_ENTRI_IDT);
}
