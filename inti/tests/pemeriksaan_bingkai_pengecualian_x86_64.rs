use inti_nusantara::bingkai_pengecualian_x86_64::BingkaiPengecualianX86_64;
use core::mem::{align_of, size_of};

fn contoh() -> BingkaiPengecualianX86_64 {
    BingkaiPengecualianX86_64::baru(
        15, 14, 13, 12, 11, 10, 9, 8, 5, 7, 6, 3, 2, 1, 0,
        14, 0xA, 0xFFFF_8000_0000_1234, 0x08, 0x202,
        0xFFFF_9000_0000_0000, 0x10,
    )
}

#[test]
fn bingkai_memiliki_tata_letak_c_dan_ukuran_tertentu() {
    assert_eq!(size_of::<BingkaiPengecualianX86_64>(), 22 * 8);
    assert_eq!(align_of::<BingkaiPengecualianX86_64>(), 8);
}

#[test]
fn bingkai_menyimpan_semua_register_umum() {
    let bingkai = contoh();
    assert_eq!(bingkai.r15, 15);
    assert_eq!(bingkai.r8, 8);
    assert_eq!(bingkai.rbp, 5);
    assert_eq!(bingkai.rdi, 7);
    assert_eq!(bingkai.rsi, 6);
    assert_eq!(bingkai.rdx, 3);
    assert_eq!(bingkai.rcx, 2);
    assert_eq!(bingkai.rbx, 1);
    assert_eq!(bingkai.rax, 0);
}

#[test]
fn bingkai_menyimpan_metadata_dan_frame_cpu() {
    let bingkai = contoh();
    assert_eq!(bingkai.vektor(), 14);
    assert_eq!(bingkai.kode_kesalahan(), 0xA);
    assert_eq!(bingkai.alamat_instruksi(), 0xFFFF_8000_0000_1234);
    assert_eq!(bingkai.pemilih_kode, 0x08);
    assert_eq!(bingkai.bendera, 0x202);
    assert_eq!(bingkai.penunjuk_tumpukan, 0xFFFF_9000_0000_0000);
    assert_eq!(bingkai.pemilih_tumpukan, 0x10);
}

#[test]
fn slot_kode_kesalahan_nol_dapat_mewakili_vektor_tanpa_kode_cpu() {
    let bingkai = BingkaiPengecualianX86_64::baru(
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        3, 0, 0x1000, 0x08, 0x202, 0x8000, 0x10,
    );
    assert_eq!(bingkai.vektor(), 3);
    assert_eq!(bingkai.kode_kesalahan(), 0);
}
