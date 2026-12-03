//! # Lesson 06.04 — Trait standar penting dan `#[derive]`
//!
//! **Difficulty:** Menengah · **Fase:** 06-traits-generics-and-lifetimes
//! **Konsep:** `Debug`, `Display`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Ord`, `Default`, `From`
//! **Prasyarat:** `traits2`
//! **Jalankan:** `cargo run --example derive1`
//! **Hasil belajar:** kamu bisa memilih derive yang tepat dan tahu kapan harus
//! menulis implementasi manual.
//!
//! ## Penjelasan
//!
//! | Trait | Bisa derive? | Catatan |
//! | --- | --- | --- |
//! | `Debug` | ya | `{:?}`, untuk developer |
//! | `Display` | **tidak** | `{}`, untuk pengguna; tulis manual |
//! | `Clone` | ya | salinan eksplisit (bisa mahal) |
//! | `Copy` | ya | salinan implisit; butuh `Clone`, semua field `Copy` |
//! | `PartialEq`/`Eq` | ya | `==`; `Eq` syarat tambahan (tanpa `NaN`) |
//! | `PartialOrd`/`Ord` | ya | `<`, `sort` |
//! | `Hash` | ya | untuk key `HashMap` |
//! | `Default` | ya | `Default::default()` |
//! | `From`/`Into` | **tidak** | `From` manual; `Into` otomatis |
//!
//! Urutan derive yang lazim: `#[derive(Debug, Clone, PartialEq)]`.
//!
//! `Display` ditulis manual karena format untuk pengguna adalah keputusan desain,
//! bukan sesuatu yang bisa ditebak compiler (apakah `{}` untuk `User` menampilkan
//! nama saja, atau nama + umur?).
//!
//! `Ord` pada struct mengurutkan berdasarkan urutan **deklarasi field** —
//! sering mengejutkan. Untuk urutan bisnis yang jelas, implementasikan manual
//! atau pakai `sort_by_key` di tempat pemakaian.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! debug    : Versi { mayor: 1, minor: 2 }
//! display  : v1.2
//! clone    : Versi { mayor: 1, minor: 2 }
//! sama     : true
//! urut     : [v1.0, v1.2, v2.0]
//! default  : Versi { mayor: 0, minor: 0 }
//! from u16 : Versi { mayor: 3, minor: 4 }
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan `Display` ke dalam `#[derive(...)]`. Error `E0774: 'Display'
//!    is not a derive macro` — bukti bahwa ia harus manual.
//! 2. Ganti urutan field `Versi` menjadi `{ minor, mayor }` dan urutkan ulang.
//!    Hasilnya berubah karena `Ord` mengikuti urutan deklarasi.
//! 3. Implementasikan `impl From<u16> for Versi` dengan bit-shift dan panggil
//!    `.into()` untuk melihat konversi otomatis.
//!
//! ## Latihan
//!
//! Buat `struct Suhu(f64)` dengan `Display` yang mencetak `"23.5°C"`, plus
//! `PartialEq` manual yang membandingkan dengan toleransi 0.01 supaya
//! `Suhu(23.500) == Suhu(23.501)`.
//!
//! ## Kesalahan umum
//!
//! Menambahkan `Copy` pada struct yang berisi `String`. Error `E0204: the trait
//! 'Copy' cannot be implemented for this type; field 'nama' does not implement
//! 'Copy'`. `String` memiliki data heap, jadi menyalinnya harus eksplisit
//! (`.clone()`). Hanya tambahkan `Copy` untuk tipe kecil berisi data stack.

use std::fmt;

/// `Copy` butuh semua field `Copy`; struct ini berisi dua u32 sehingga aman.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Versi {
    mayor: u32,
    minor: u32,
}

/// `Display` ditulis manual: format untuk pengguna.
impl fmt::Display for Versi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v{}.{}", self.mayor, self.minor)
    }
}

/// Konversi dari satu angka: 3 * 100 + 4 -> v3.4 pada contoh ini.
impl From<u16> for Versi {
    fn from(n: u16) -> Self {
        Versi {
            mayor: u32::from(n / 100),
            minor: u32::from(n % 100),
        }
    }
}

fn main() {
    let v = Versi { mayor: 1, minor: 2 };

    println!("debug    : {v:?}");
    println!("display  : {v}");
    println!("clone    : {:?}", v.clone());
    println!("sama     : {}", v == Versi { mayor: 1, minor: 2 });

    // Ord hasil derive: membandingkan field sesuai urutan deklarasi.
    let mut daftar = [
        Versi { mayor: 2, minor: 0 },
        Versi { mayor: 1, minor: 2 },
        Versi { mayor: 1, minor: 0 },
    ];
    daftar.sort();
    let tampil: Vec<String> = daftar.iter().map(|x| x.to_string()).collect();
    println!("urut     : {tampil:?}");

    println!("default  : {:?}", Versi::default());

    // From -> Into otomatis tersedia.
    let dari: Versi = 304_u16.into();
    println!("from u16 : {dari:?}");
}
