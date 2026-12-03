//! Integration test: menguji crate dari **luar**, seperti pemakai library.
//!
//! Perbedaan penting dengan unit test:
//!
//! - File ini adalah crate terpisah, jadi hanya bisa mengakses item `pub`.
//! - Tidak ada `use super::*`; semua akses lewat nama crate library:
//!   `rust_learning_lab::...`.
//! - Dijalankan dengan `cargo test --test integration_test`.
//!
//! Cakupan test ini menyentuh API publik yang dipakai oleh example dan proyek,
//! sehingga kerusakan kontrak library langsung terlihat.

use rust_learning_lab::greeting;
use rust_learning_lab::math::{MathError, gcd, parse_number, safe_div};
use rust_learning_lab::text::{slugify, word_count, word_frequencies};

#[test]
fn greeting_memakai_nama() {
    assert_eq!(greeting("Budi"), "Halo, Budi!");
    assert_eq!(greeting(""), "Halo, !");
}

#[test]
fn word_count_menghitung_kata() {
    assert_eq!(word_count("satu dua tiga"), 3);
    assert_eq!(word_count("   "), 0);
    assert_eq!(word_count("a\tb\nc"), 3);
}

#[test]
fn word_frequencies_mengabaikan_tanda_baca() {
    let frek = word_frequencies("Rust, rust! RUST?");
    assert_eq!(frek.get("rust"), Some(&3));
    assert!(frek.keys().all(|k| k.chars().all(|c| c.is_alphanumeric())));
}

#[test]
fn slugify_menghasilkan_slug_valid() {
    assert_eq!(slugify("Belajar Rust: Dasar!"), "belajar-rust-dasar");
    assert_eq!(slugify("--a--b--"), "a-b");
    // Slug tidak boleh mengandung karakter aneh dan tidak diawali/diakhiri '-'.
    for input in ["  X  ", "A B C", "!!!"] {
        let s = slugify(input);
        assert!(!s.starts_with('-') && !s.ends_with('-'), "slug {s:?}");
    }
}

#[test]
fn safe_div_mengembalikan_error_bukan_panic() {
    assert_eq!(safe_div(9, 3).unwrap(), 3);
    assert!(matches!(safe_div(1, 0), Err(MathError::DivisionByZero)));
}

#[test]
fn parse_number_melaporkan_input_asal() {
    let err = parse_number("abc").unwrap_err();
    // Pesan error harus memuat input aslinya agar bisa ditampilkan ke pengguna.
    assert!(err.to_string().contains("abc"), "pesan: {err}");
}

#[test]
fn gcd_komutatif() {
    assert_eq!(gcd(48, 18), 6);
    assert_eq!(gcd(18, 48), 6);
    assert_eq!(gcd(7, 0), 7);
}
