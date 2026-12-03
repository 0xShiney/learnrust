//! # rust-learning-lab (library)
//!
//! Crate library kecil yang dipakai bersama oleh beberapa lesson dan proyek.
//! Tujuannya bukan menjadi library produksi, tapi memberi contoh nyata tentang:
//!
//! - memisahkan *library crate* (`src/lib.rs`) dari *binary crate* (`src/main.rs`),
//! - unit test di dalam modul (`cargo test`),
//! - doc test di dalam dokumentasi (`cargo test --doc`),
//! - error type kustom dengan `thiserror`.
//!
//! Contoh cepat:
//!
//! ```
//! use rust_learning_lab::text::word_count;
//!
//! assert_eq!(word_count("belajar rust itu seru"), 4);
//! ```
//!
//! ```should_panic
//! use rust_learning_lab::math::safe_div;
//!
//! // Pembagian dengan nol menghasilkan Err, bukan panic, jadi ini akan panic
//! // ketika kita paksa nilainya dengan `.unwrap()`.
//! let _ = safe_div(10, 0).unwrap();
//! ```

pub mod math;
pub mod text;

/// Versi paket, diambil dari `Cargo.toml` saat compile-time.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Mengembalikan sapaan singkat yang dipakai di beberapa lesson.
///
/// ```
/// assert_eq!(rust_learning_lab::greeting("Rustacean"), "Halo, Rustacean!");
/// ```
pub fn greeting(name: &str) -> String {
    format!("Halo, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_menyisipkan_nama() {
        assert_eq!(greeting("Ana"), "Halo, Ana!");
    }
}
