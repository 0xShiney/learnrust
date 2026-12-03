//! # Lesson 05.02 — Operator `?`
//!
//! **Difficulty:** Menengah · **Fase:** 05-error-handling
//! **Konsep:** `?`, propagasi error, konversi otomatis lewat `From`, `main` -> `Result`
//! **Prasyarat:** `result1`
//! **Jalankan:** `cargo run --example question1`
//! **Hasil belajar:** kamu bisa menulis fungsi yang meneruskan error tanpa
//! `match` bertingkat, dan tahu apa yang sebenarnya dilakukan `?`.
//!
//! ## Penjelasan
//!
//! `expr?` pada `Result` berarti:
//!
//! - bila `Ok(v)` → hasilkan `v` dan lanjutkan,
//! - bila `Err(e)` → **kembalikan** `Err(From::from(e))` dari fungsi saat ini.
//!
//! Karena memakai `From::from`, error dari tipe berbeda bisa dikonversi otomatis
//! asalkan ada implementasi `From<E1> for E2`. Inilah kenapa fungsi dengan return
//! `Result<T, Box<dyn Error>>` atau `anyhow::Result<T>` bisa memakai `?` pada
//! banyak jenis error sekaligus.
//!
//! Syarat: fungsi tempat `?` dipakai **harus** mengembalikan `Result` (atau
//! `Option` untuk `?` pada `Option`).
//!
//! `fn main()` boleh mengembalikan `Result<(), E>`; bila `Err`, program keluar
//! dengan kode 1 dan mencetak error lewat `Debug`.
//!
//! Dibanding `match` berlapis, `?` membuat kode jauh lebih datar:
//!
//! ```text
//! let a = langkah1()?;
//! let b = langkah2(a)?;
//! Ok(langkah3(b))
//! ```
//!
//! ## Output yang diharapkan
//!
//! ```text
//! hasil 1     : Ok(60)
//! hasil 2     : Err(Domain("input kosong"))
//! hasil 3     : Err(Domain("bukan angka: x"))
//! main selesai dengan hasil: Ok(10)
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `?` pada `let n = parse(teks)?;`. Compiler mengeluh tipe `Result`
//!    tidak bisa dipakai sebagai `i32` — dan menyarankan `?`. Baca sarannya.
//! 2. Ubah return type `hitung` menjadi `Result<i32, String>` dan hapus
//!    `impl From<ErrorDomain> for String`. Error `E0277` menjelaskan `?` butuh
//!    konversi yang tidak ada.
//! 3. Tambahkan `if teks == "boom" { return Err(ErrorDomain::Domain("boom")); }`
//!    di awal `hitung` dan jalankan untuk melihat jalur early return.
//!
//! ## Latihan
//!
//! Buat tiga fungsi bertingkat (`baca`, `parse_baris`, `hitung_total`) yang
//! semuanya bisa gagal dengan tipe error berbeda, lalu satukan di `jalankan`
//! memakai `?` dan satu error enum yang mengimplementasikan `From` untuk tiap
//! tipe error.
//!
//! ## Kesalahan umum
//!
//! Memakai `?` di dalam `main()` versi lama (`fn main()`) tanpa return type.
//! Error: `the '?' operator can only be used in a function that returns
//! 'Result' or 'Option'`. Perbaikannya: ubah menjadi
//! `fn main() -> Result<(), Box<dyn std::error::Error>>`.

use std::fmt;

/// Error domain aplikasi.
#[derive(Debug)]
enum ErrorDomain {
    Domain(String),
}

impl fmt::Display for ErrorDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorDomain::Domain(pesan) => write!(f, "{pesan}"),
        }
    }
}

impl std::error::Error for ErrorDomain {}

/// Konversi otomatis dipakai oleh operator `?`.
impl From<std::num::ParseIntError> for ErrorDomain {
    fn from(_: std::num::ParseIntError) -> Self {
        ErrorDomain::Domain(String::from("gagal parse angka"))
    }
}

fn parse(teks: &str) -> Result<i32, ErrorDomain> {
    if teks.trim().is_empty() {
        return Err(ErrorDomain::Domain(String::from("input kosong")));
    }
    let n = teks
        .trim()
        .parse::<i32>()
        .map_err(|_| ErrorDomain::Domain(format!("bukan angka: {teks}")))?;
    Ok(n)
}

/// Rantai tiga langkah dengan `?`: semua error langsung diteruskan.
fn hitung(teks: &str) -> Result<i32, ErrorDomain> {
    let n = parse(teks)?;
    let dua = n
        .checked_mul(2)
        .ok_or_else(|| ErrorDomain::Domain(String::from("overflow")))?;
    let dibagi = dua
        .checked_div(1)
        .ok_or_else(|| ErrorDomain::Domain(String::from("pembagian nol")))?;
    Ok(dibagi * 2)
}

fn main() -> Result<(), ErrorDomain> {
    println!("hasil 1     : {:?}", hitung("15"));
    println!("hasil 2     : {:?}", hitung("  "));
    println!("hasil 3     : {:?}", hitung("x"));

    // Error tidak dipropagasikan ke luar main: kita menanganinya di sini.
    let akhir = hitung("5");
    println!("main selesai dengan hasil: {akhir:?}");
    Ok(())
}
