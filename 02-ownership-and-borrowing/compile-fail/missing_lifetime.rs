//! DEMONSTRASI ERROR — file ini TIDAK boleh berhasil dikompilasi.
//!
//! Error yang diharapkan: E0106 (missing lifetime specifier).
//! Lihat `README.md` di direktori ini untuk versi yang benar.
//!
//! Cara mencoba:
//!   rustc --edition 2024 missing_lifetime.rs -o /tmp/out

/// Fungsi ini mengembalikan referensi, tetapi ada dua input referensi:
/// compiler tidak bisa menebak hasilnya meminjam dari `x` atau `y`.
fn terpanjang(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    println!("{}", terpanjang("a", "bb"));
}
