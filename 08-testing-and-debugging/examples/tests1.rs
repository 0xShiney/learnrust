//! # Lesson 08.01 — Unit test
//!
//! **Difficulty:** Menengah · **Fase:** 08-testing-and-debugging
//! **Konsep:** `#[test]`, `assert!`, `assert_eq!`, `#[cfg(test)]`, `mod tests`
//! **Prasyarat:** fase 07
//! **Jalankan:** `cargo test --example tests1`
//! **Hasil belajar:** kamu bisa menulis test yang menguji fungsi publik dan
//! private dari modul yang sama, dan menjalankan hanya test file ini.
//!
//! ## Penjelasan
//!
//! Test adalah fungsi biasa yang diberi atribut `#[test]`. Fungsi ini
//! **berhasil** bila tidak panic, dan **gagal** bila panic. Itu seluruh
//! mekanismenya — tidak ada assertion library wajib.
//!
//! Macro assertion yang tersedia:
//!
//! | Macro | Gagal bila |
//! | --- | --- |
//! | `assert!(cond)` | cond false |
//! | `assert_eq!(a, b)` | a != b (mencetak keduanya) |
//! | `assert_ne!(a, b)` | a == b |
//! | `assert!(cond, "pesan {x}")` | cond false, dengan pesan kustom |
//!
//! Blok `#[cfg(test)] mod tests { ... }` hanya dikompilasi saat `cargo test`,
//! sehingga tidak menambah ukuran binary produksi. Karena berada di dalam modul
//! yang sama, ia bisa mengakses item `private` lewat `use super::*;`.
//!
//! Test dijalankan **paralel** secara default (satu thread per test). Karena itu
//! test tidak boleh bergantung pada urutan atau state global yang bisa berubah.
//!
//! Catatan: contoh ini punya `main()` agar tetap bisa dijalankan dengan
//! `cargo run --example tests1`, tetapi inti pelajarannya ada di dalam `mod tests`.
//!
//! ## Output yang diharapkan
//!
//! `cargo run --example tests1`:
//!
//! ```text
//! jalankan `cargo test --example tests1` untuk melihat 4 test
//! ```
//!
//! `cargo test --example tests1`:
//!
//! ```text
//! running 4 tests
//! test tests::bagi_normal ... ok
//! test tests::bagi_nol_error ... ok
//! test tests::normalisasi_spasi ... ok
//! test tests::rata_rata_kosong ... ok
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `assert_eq!(bagi(10, 2), Some(5));` menjadi `Some(6)` dan jalankan.
//!    Assertion mencetak `left: Some(6)` / `right: Some(5)` — perhatikan bahwa
//!    Rust menampilkan **nilai aktual** lebih dulu.
//! 2. Tambahkan `#[ignore]` pada satu test lalu jalankan `cargo test --example
//!    tests1 -- --ignored` untuk menjalankannya. Berguna untuk test lambat.
//! 3. Jalankan satu test saja: `cargo test --example tests1 bagi_nol`.
//!
//! ## Latihan
//!
//! Tambahkan test untuk `rata_rata` yang mencakup: slice kosong, satu elemen,
//! dan angka negatif. Pastikan komentar menjelaskan **mengapa** hasil itu benar,
//! bukan hanya angkanya.
//!
//! ## Kesalahan umum
//!
//! Test yang saling bergantung pada state global (mis. menulis file yang sama).
//! Karena test berjalan paralel, hasilnya bisa gagal acak. Solusi: pakai data
//! unik per test (`std::env::temp_dir()` + nama test), atau jalankan dengan
//! `--test-threads=1` hanya saat debugging.

/// Pembagian yang aman.
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

/// Rata-rata; `None` untuk slice kosong.
fn rata_rata(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }
    Some(data.iter().sum::<f64>() / data.len() as f64)
}

/// Menghapus spasi berlebih.
fn normalisasi(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn main() {
    println!("jalankan `cargo test --example tests1` untuk melihat 4 test");

    // Demo hasil fungsi supaya contoh ini juga "hidup" saat dijalankan.
    println!("bagi(10, 2) = {:?}", bagi(10, 2));
    println!("normalisasi = {:?}", normalisasi("  a   b  "));
    println!("rata_rata   = {:?}", rata_rata(&[1.0, 2.0, 3.0]));
}

#[cfg(test)]
mod tests {
    // `use super::*` mengimpor semua item dari modul induk, termasuk yang
    // private. Inilah keunggulan unit test di modul yang sama.
    use super::*;

    #[test]
    fn bagi_normal() {
        assert_eq!(bagi(10, 2), Some(5));
    }

    #[test]
    fn bagi_nol_error() {
        assert_eq!(bagi(10, 0), None);
    }

    #[test]
    fn rata_rata_kosong() {
        assert_eq!(rata_rata(&[]), None);
    }

    #[test]
    fn normalisasi_spasi() {
        assert_eq!(normalisasi("  a   b  "), "a b");
        // Dua assert dalam satu test: keduanya harus lolos.
        assert_eq!(normalisasi(""), "");
    }
}
