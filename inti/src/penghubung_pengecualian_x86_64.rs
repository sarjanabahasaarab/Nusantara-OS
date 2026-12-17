//! Penghubung aman antara bingkai pengecualian x86-64 dan pengarah interupsi umum.
//! Tidak memanggil handler dan tidak membaca memori/tumpukan perangkat keras.

use crate::bingkai_pengecualian_x86_64::BingkaiPengecualianX86_64;
use crate::interupsi::{KesalahanInterupsi, KonteksInterupsi, JUMLAH_MAKSIMUM_INTERUPSI};

/// Mengubah bingkai x86-64 menjadi konteks umum setelah memvalidasi nomor vektor.
/// Nilai vektor yang tidak dapat diwakili atau berada di luar kapasitas pengarah
/// ditolak sebelum pemanggil mencoba meneruskannya ke handler.
pub fn konteks_dari_bingkai(
    bingkai: &BingkaiPengecualianX86_64,
) -> Result<KonteksInterupsi, KesalahanInterupsi> {
    let nomor = u16::try_from(bingkai.vektor()).map_err(|_| KesalahanInterupsi::NomorDiLuarBatas)?;
    if nomor as usize >= JUMLAH_MAKSIMUM_INTERUPSI {
        return Err(KesalahanInterupsi::NomorDiLuarBatas);
    }
    Ok(KonteksInterupsi::baru(
        nomor,
        bingkai.kode_kesalahan(),
        bingkai.alamat_instruksi(),
    ))
}
