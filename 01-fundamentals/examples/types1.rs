//! # Lesson 01.04 — Tipe scalar, inference, dan casting
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** integer, float, bool, char, inference, `as`, overflow
//! **Prasyarat:** `variables2`
//! **Jalankan:** `cargo run --example types1`
//! **Hasil belajar:** kamu bisa memilih tipe angka yang tepat, membaca pesan
//! "type annotations needed", dan tahu kapan casting aman.
//!
//! ## Penjelasan
//!
//! Rust punya empat kelompok tipe scalar: integer, float, `bool`, dan `char`.
//!
//! Integer bertanda: `i8 i16 i32 i64 i128 isize`.
//! Integer tak bertanda: `u8 u16 u32 u64 u128 usize`.
//! Angka di belakang nama adalah ukuran bit. `isize`/`usize` mengikuti arsitektur
//! (64-bit di mesin modern) dan dipakai untuk indeks.
//!
//! Default integer adalah `i32`, default float `f64`. Rust **tidak** melakukan
//! konversi implisit antar tipe angka: `i32 + i64` adalah error. Gunakan `as`
//! untuk cast eksplisit, atau `.into()` bila ada implementasi `From`.
//!
//! `char` adalah satu karakter Unicode dan ditulis dengan kutip tunggal: `'a'`.
//! Ia 4 byte, bukan 1 — ini alasan `String` tidak bisa diindeks seperti array.
//!
//! Overflow: di mode debug, overflow mem-panic; di mode release, nilainya
//! membungkus (wrap) diam-diam kecuali kamu memakai `checked_*`, `saturating_*`,
//! atau `wrapping_*`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! i32   : -42
//! u8    : 255
//! f64   : 3.5
//! bool  : true
//! char  : ꦫ (3 byte di UTF-8)
//! cast  : 10 / 4 = 2 (integer) dan 2.50 (float)
//! checked: None
//! saturating: 255
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `let a: i32 = 10;` menjadi `let a = 10_u8;` lalu jalankan
//!    `a + 300` — muncul `error: literal out of range for 'u8'`. Ini bucket
//!    error compile-time, bukan panic.
//! 2. Ubah `b` menjadi `4.0` dan hapus cast `. as f64`. Perhatikan error
//!    `E0308: mismatched types`, lalu perbaiki dengan membuat kedua operan `f64`.
//! 3. Tambahkan `let wrap = 255u8.wrapping_add(1);` dan bandingkan dengan
//!    `255u8.saturating_add(1)`. Keduanya tidak panic, hasilnya berbeda.
//!
//! ## Latihan
//!
//! Hitung rata-rata dari tiga nilai `u32` tanpa kehilangan pecahan. Kamu perlu
//! cast ke `f64` sebelum pembagian; jelaskan di komentar kenapa cast setelah
//! pembagian menghasilkan jawaban salah.
//!
//! ## Kesalahan umum
//!
//! Mengharapkan pembagian integer menghasilkan pecahan:
//!
//! ```text
//! let hasil = 10 / 4;      // 2, bukan 2.5
//! let hasil = 10 as f64 / 4 as f64; // 2.5
//! ```
//!
//! Error yang sering muncul saat tipe belum jelas:
//! `error[E0282]: type annotations needed` — tambahkan anotasi, misalnya
//! `let n: u64 = ...` atau `let n = 5u64;`.

fn main() {
    // Tipe eksplisit. Nilai negatif berarti harus signed (i*).
    let a: i32 = -42;
    // Nilai maksimum u8 adalah 255.
    let b: u8 = 255;
    // f64 = float 64-bit (double precision).
    let c: f64 = 3.5;
    let aktif: bool = true;
    let huruf: char = 'ꦫ'; // aksara Jawa, 3 byte dalam UTF-8

    println!("i32   : {a}");
    println!("u8    : {b}");
    println!("f64   : {c}");
    println!("bool  : {aktif}");
    println!("char  : {huruf} ({} byte di UTF-8)", huruf.len_utf8());

    // Pembagian integer membuang bagian pecahan.
    let bulat = 10 / 4;
    // Cast eksplisit sebelum pembagian supaya tidak kehilangan pecahan.
    let pecahan = 10_f64 / 4_f64;
    println!("cast  : 10 / 4 = {bulat} (integer) dan {pecahan:.2} (float)");

    // Operasi aman: mengembalikan Option, tidak pernah panic.
    let berlebih = 250u8.checked_add(10);
    println!("checked: {berlebih:?}");

    // Saturasi: berhenti di batas tipe.
    println!("saturating: {}", 250u8.saturating_add(10));

    // `as` dari float ke integer memotong (truncate) ke arah nol.
    let potong = 9.99_f64 as i32;
    println!("9.99 as i32 = {potong}");
}
