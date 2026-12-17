#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Fondasi inti yang bebas alokasi memori dinamis.
//! Kode ini belum menjadi kernel yang dapat melakukan boot mandiri.

pub mod keadaan;
pub mod bingkai;
pub mod interupsi;
pub mod idt_x86_64;
pub mod idtr_x86_64;
pub mod pengecualian_x86_64;
pub mod bingkai_pengecualian_x86_64;
pub mod penghubung_pengecualian_x86_64;
pub mod memori;
pub mod pemuat;

pub use keadaan::{Arsitektur, KeadaanInti, TahapMulai};
pub use bingkai::{KesalahanBingkai, PengelolaBingkai, UKURAN_BINGKAI};
pub use interupsi::{KesalahanInterupsi, KonteksInterupsi, PengarahInterupsi, JUMLAH_MAKSIMUM_INTERUPSI};
pub use memori::{JenisWilayah, WilayahMemori};
pub use pemuat::{InformasiPemuat, KesalahanPemuat, TANDA_PEMUAT, VERSI_PEMUAT};
