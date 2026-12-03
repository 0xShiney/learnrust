//! # Lesson 01.08 — `if`, `match`, dan `if let`
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** `if` sebagai expression, `match`, pattern, `if let`
//! **Prasyarat:** `functions1`
//! **Jalankan:** `cargo run --example control_flow1`
//! **Hasil belajar:** kamu bisa mengendalikan alur program dan tahu kenapa
//! `match` lebih aman daripada rantai `if` untuk data berbentuk enum.
//!
//! ## Penjelasan
//!
//! Kondisi `if` **wajib** bertipe `bool`. Tidak ada "truthy" seperti di
//! JavaScript atau Python: `if 1 { }` adalah error kompilasi.
//!
//! `if/else` adalah **expression**, jadi bisa langsung menghasilkan nilai:
//! `let x = if c { 1 } else { 2 };`. Kedua cabang harus bertipe sama.
//!
//! `match` mencocokkan nilai dengan serangkaian *pattern*. Ia harus **exhaustive**
//! — semua kemungkinan wajib ditangani, atau pakai lengan `_`. Compiler yang
//! memverifikasi ini, bukan kamu.
//!
//! `if let` dipakai saat hanya satu pattern yang menarik perhatian, misalnya
//! hanya `Some(x)` dan sisanya diabaikan. Fase 04 membahas `let else` dan
//! destructuring yang lebih kaya.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! nilai 75 -> B
//! status: Lulus
//! angka 3 dalam kata: tiga
//! angka 9 dalam kata: banyak
//! suhu 21.5 -> sejuk (dari if let)
//! 1 bukan kelipatan 3
//! kelipatan 3 -> Fizz
//! 5 bukan kelipatan 3
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan lengan `2 => "dua"` pada `kata_angka` lalu hapus lengan `_`.
//!    Compiler memberi peringatan bukan error untuk integer, tapi untuk enum
//!    (`Option`, `Result`) menghapus lengan akan menjadi error `E0004:
//!    non-exhaustive patterns`. Ini inti keamanan `match`.
//! 2. Ubah `let status = if lulus { ... }` sehingga satu cabang mengembalikan
//!    `"lulus"` dan cabang lain `42`. Muncul `E0308: if and else have
//!    incompatible types`.
//! 3. Coba `let suhu: Option<f64> = None;` lalu jalankan ulang. Lengan `if let`
//!    tidak dieksekusi dan `else` yang berjalan.
//!
//! ## Latihan
//!
//! Buat fungsi `fn hari_kerja(hari: u8) -> bool` yang memakai `match` untuk
//! hari 1..=5 (kerja) dan 6..=7 (libur), serta menolak nilai lain dengan
//! `false`. Cetak hasilnya untuk semua hari 1..=8.
//!
//! ## Kesalahan umum
//!
//! Menulis `if x = 5`. Rust tidak punya assignment-as-expression seperti C.
//! Error: `error[E0308]: mismatched types ... found '()'` disertai saran
//! memakai `==`. Ini mencegah bug klasik `if (x = 5)` di C/C++.

/// `match` pada integer.
fn kata_angka(n: u32) -> &'static str {
    match n {
        0 => "nol",
        1 => "satu",
        2 => "dua",
        3 => "tiga",
        // Lengan `_` menangkap semua nilai lain (wajib bila tidak exhaustive).
        _ => "banyak",
    }
}

fn main() {
    // `if` sebagai expression yang menghasilkan nilai.
    let nilai: u32 = 75;
    let huruf = if nilai >= 85 {
        "A"
    } else if nilai >= 70 {
        "B"
    } else {
        "C"
    };
    println!("nilai {nilai} -> {huruf}");

    // Kondisi harus bool; operator perbandingan menghasilkan bool.
    let lulus = nilai >= 60;
    let status = if lulus { "Lulus" } else { "Tidak lulus" };
    println!("status: {status}");

    println!("angka 3 dalam kata: {}", kata_angka(3));
    println!("angka 9 dalam kata: {}", kata_angka(9));

    // `if let` hanya peduli pada satu pattern.
    let suhu: Option<f64> = Some(21.5);
    if let Some(t) = suhu {
        println!("suhu {t} -> sejuk (dari if let)");
    } else {
        println!("suhu tidak tersedia");
    }

    // `match` dengan kondisi tambahan memakai guard `if`.
    for n in [1, 3, 5] {
        match n % 3 {
            // Guard: lengan ini hanya cocok jika n % 3 == 0.
            0 if n != 0 => println!("kelipatan 3 -> Fizz"),
            0 => println!("nol"),
            _ => println!("{n} bukan kelipatan 3"),
        }
    }
}
