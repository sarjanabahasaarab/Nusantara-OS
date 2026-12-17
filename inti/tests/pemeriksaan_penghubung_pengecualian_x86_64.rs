use inti_nusantara::bingkai_pengecualian_x86_64::BingkaiPengecualianX86_64;
use inti_nusantara::interupsi::KesalahanInterupsi;
use inti_nusantara::penghubung_pengecualian_x86_64::konteks_dari_bingkai;

fn bingkai(vektor: u64, kode: u64, rip: u64) -> BingkaiPengecualianX86_64 {
    BingkaiPengecualianX86_64::baru(
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        vektor, kode, rip, 8, 0x202, 0x8000, 16,
    )
}

#[test]
fn bingkai_dikonversi_ke_konteks_interupsi() {
    let konteks = konteks_dari_bingkai(&bingkai(14, 0x5, 0xFFFF_8000_0000_1000)).unwrap();
    assert_eq!(konteks.nomor(), 14);
    assert_eq!(konteks.kode_kesalahan(), 0x5);
    assert_eq!(konteks.alamat_instruksi(), 0xFFFF_8000_0000_1000);
}

#[test]
fn perubahan_alamat_instruksi_tidak_mengubah_data_bingkai_asli() {
    let sumber = bingkai(3, 0, 0x1000);
    let mut konteks = konteks_dari_bingkai(&sumber).unwrap();
    konteks.atur_alamat_instruksi(0x2000);
    assert_eq!(konteks.alamat_instruksi(), 0x2000);
    assert_eq!(sumber.alamat_instruksi(), 0x1000);
}

#[test]
fn vektor_di_atas_kapasitas_pengarah_ditolak() {
    assert_eq!(
        konteks_dari_bingkai(&bingkai(1024, 0, 0x1000)),
        Err(KesalahanInterupsi::NomorDiLuarBatas),
    );
}

#[test]
fn vektor_yang_tidak_mu_at_dalam_u16_ditolak() {
    assert_eq!(
        konteks_dari_bingkai(&bingkai(u64::MAX, 0, 0x1000)),
        Err(KesalahanInterupsi::NomorDiLuarBatas),
    );
}
