//! Bentuk bingkai pengecualian x86-64 yang dinormalisasi untuk kontrak stub masa depan.
//! Tipe ini hanya merepresentasikan data; tidak membaca atau mengubah tumpukan CPU.

/// Bingkai seragam yang harus dibentuk stub assembly sebelum memanggil kode Rust.
///
/// Susunan memori dimulai dari R15 dan berakhir pada SS. Stub wajib menyediakan
/// slot vector dan error_code untuk semua pengecualian: untuk vektor yang tidak
/// mendorong kode kesalahan, stub harus menyisipkan nilai nol sebagai pengganti.
/// Stub juga wajib menormalkan RSP dan SS, karena CPU tidak selalu mendorong
/// keduanya pada interupsi dengan tingkat privilege yang sama.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BingkaiPengecualianX86_64 {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rbp: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rbx: u64,
    pub rax: u64,
    pub vektor: u64,
    pub kode_kesalahan: u64,
    pub alamat_instruksi: u64,
    pub pemilih_kode: u64,
    pub bendera: u64,
    pub penunjuk_tumpukan: u64,
    pub pemilih_tumpukan: u64,
}

impl BingkaiPengecualianX86_64 {
    /// Membuat bingkai dengan nilai register dan frame CPU yang sudah dinormalisasi.
    #[allow(clippy::too_many_arguments)]
    pub const fn baru(
        r15: u64, r14: u64, r13: u64, r12: u64, r11: u64, r10: u64,
        r9: u64, r8: u64, rbp: u64, rdi: u64, rsi: u64, rdx: u64,
        rcx: u64, rbx: u64, rax: u64, vektor: u64, kode_kesalahan: u64,
        alamat_instruksi: u64, pemilih_kode: u64, bendera: u64,
        penunjuk_tumpukan: u64, pemilih_tumpukan: u64,
    ) -> Self {
        Self { r15, r14, r13, r12, r11, r10, r9, r8, rbp, rdi, rsi,
            rdx, rcx, rbx, rax, vektor, kode_kesalahan, alamat_instruksi,
            pemilih_kode, bendera, penunjuk_tumpukan, pemilih_tumpukan }
    }

    pub const fn vektor(&self) -> u64 { self.vektor }
    pub const fn kode_kesalahan(&self) -> u64 { self.kode_kesalahan }
    pub const fn alamat_instruksi(&self) -> u64 { self.alamat_instruksi }
}
