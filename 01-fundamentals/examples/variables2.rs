//! # Lesson 01.03 — `const`, `static`, dan shadowing
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** `const`, `static`, shadowing dengan `let`
//! **Prasyarat:** `variables1`
//! **Jalankan:** `cargo run --example variables2`
//! **Hasil belajar:** kamu bisa memilih antara `let`, `const`, dan `static`,
//! serta memakai shadowing untuk mengubah tipe nilai secara bertahap.
//!
//! ## Penjelasan
//!
//! Tiga cara "menyimpan nilai" yang sering tertukar:
//!
//! | Bentuk | Kapan dievaluasi | Bisa diubah | Scope |
//! | --- | --- | --- | --- |
//! | `let` | runtime | ya, jika `mut` | blok |
//! | `const` | compile-time | tidak pernah | seluruh program (inline) |
//! | `static` | compile-time, satu alamat memori | tidak (butuh `unsafe`/`Mutex` untuk `mut`) | seluruh program |
//!
//! `const` **wajib** menulis tipe secara eksplisit dan nilainya harus bisa
//! dihitung saat compile-time (konstanta, literal, operasi aritmetika, `const fn`).
//! `static` dipakai saat kita benar-benar butuh alamat tetap di memori, misalnya
//! untuk data besar yang tidak ingin diduplikasi compiler.
//!
//! **Shadowing** berarti membuat binding baru dengan nama yang sama. Binding
//! lama tetap ada sampai bloknya berakhir, tapi tidak bisa diakses lewat nama
//! itu lagi. Keuntungan: boleh mengganti tipe, dan tidak perlu nama seperti
//! `input_str` / `input_num`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! Maksimum percobaan: 3
//! Nama aplikasi    : lab
//! Batas waktu (ms) : 1500
//! input mentah     : "42"
//! input sebagai i32: 42
//! total            : 84
//! ```
//!
//! ## Eksperimen
//!
//! 1. Pindahkan `const MAX_PERCOBAAN` ke dalam `fn main()` lalu coba akses dari
//!    fungsi lain di file yang sama. `const` tetap bisa dipakai di mana saja
//!    dalam modul, tapi menaruhnya di dalam fungsi membatasi visibilitasnya
//!    pada fungsi itu saja — perhatikan bedanya.
//! 2. Buat shadowing tanpa `mut` untuk menaikkan nilai:
//!    `let x = 1; let x = x + 1;`. Bandingkan dengan `let mut x = 1; x += 1;`.
//!    Keduanya berhasil, tapi hanya versi shadowing yang boleh mengganti tipe.
//! 3. Coba `const BUKAN_KONSTANTA: i32 = "halo".len() as i32;` — ini gagal
//!    karena `.len()` bukan `const fn`.
//!
//! ## Latihan
//!
//! Simulasikan pembacaan konfigurasi: mulai dari `input: &str = "  120 "`,
//! lakukan shadowing dua kali — pertama `trim()` (tetap `&str`), lalu
//! `parse::<u32>()` — dan cetak hasilnya. Solusi:
//! `exercises/beginner/solutions/ex_basics1.rs` (bagian kedua).
//!
//! ## Kesalahan umum
//!
//! Menulis `const X: i32 = hitung();` padahal `hitung` bukan `const fn`.
//! Error-nya: `error[E0015]: cannot call non-const fn 'hitung' in constant`.
//! Perbaiki dengan (`const fn`) atau ubah `const` menjadi `let` di dalam fungsi.

/// Konstanta compile-time. Tipe wajib ditulis eksplisit.
const MAX_PERCOBAAN: u32 = 3;

/// Konstanta string; `&'static str` adalah tipe sebenarnya.
const NAMA_APLIKASI: &str = "lab";

/// `static` punya alamat memori tetap. Package ini menggabungkan `static`
/// dengan tipe `u64` biasa — tanpa `mut` sehingga aman dibaca dari mana pun.
static BATAS_WAKTU_MS: u64 = 1_500;

fn main() {
    println!("Maksimum percobaan: {MAX_PERCOBAAN}");
    println!("Nama aplikasi    : {NAMA_APLIKASI}");
    println!("Batas waktu (ms) : {BATAS_WAKTU_MS}");

    // Shadowing 1: masih &str.
    let input = "42";
    println!("input mentah     : {input:?}");

    // Shadowing 2: nama sama, tipe berbeda (i32). Binding lama masih hidup
    // secara teknis, tapi tidak bisa diakses dengan nama `input` lagi.
    // `unwrap()` di sini hanya untuk lesson awal; fase 05 membahas `?`.
    let input: i32 = input.parse().unwrap_or(0);
    println!("input sebagai i32: {input}");

    // Shadowing 3: mengubah nilai tanpa `mut`.
    let total = input * 2;
    println!("total            : {total}");
}
