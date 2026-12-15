#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Fondasi inti yang bebas alokasi memori dinamis.
//! Kode ini belum menjadi kernel yang dapat melakukan boot mandiri.

pub mod keadaan;
pub mod memori;

pub use keadaan::{Arsitektur, KeadaanInti, TahapMulai};
pub use memori::{JenisWilayah, WilayahMemori};
