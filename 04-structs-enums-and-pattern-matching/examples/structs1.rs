//! # Lesson 04.01 — Struct
//!
//! **Difficulty:** Pemula–Menengah · **Fase:** 04-structs-enums-and-pattern-matching
//! **Konsep:** named struct, tuple struct, unit struct, `#[derive]`, update syntax
//! **Prasyarat:** fase 03
//! **Jalankan:** `cargo run --example structs1`
//! **Hasil belajar:** kamu bisa mendefinisikan tipe sendiri, memberi trait dasar
//! dengan `#[derive]`, dan memakai struct update syntax.
//!
//! ## Penjelasan
//!
//! Tiga bentuk struct:
//!
//! - **named** — field bernama: `struct User { nama: String }`. Paling jelas.
//! - **tuple struct** — field tanpa nama: `struct Meter(f64);`. Berguna untuk
//!   memberi makna pada tipe dasar (newtype) tanpa biaya runtime.
//! - **unit struct** — tanpa field: `struct Penanda;`. Dipakai sebagai tipe
//!   penanda (marker) atau saat mengimplementasikan trait.
//!
//! `#[derive(Debug, Clone, PartialEq)]` meminta compiler menulis implementasi
//! trait standar. Ini bukan sihir: derive hanya Andaikan field-nya juga
//! mengimplementasikan trait tersebut.
//!
//! Struct update syntax `..lama` memakai field yang tidak disebut dari variabel
//! lain — tetapi hanya untuk field yang bertipe `Copy`; field `String` akan
//! **dipindahkan** keluar dari `lama`, sehingga `lama` tidak bisa dipakai lagi
//! secara utuh.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! user        : User { nama: "Ana", umur: 27, aktif: true }
//! nama        : Ana
//! user2       : User { nama: "Ana", umur: 28, aktif: true }
//! jarak       : 1500 m
//! penanda     : Penanda
//! sama?       : true
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `Debug` dari `#[derive(...)]` lalu `println!("{user:?}")`. Error
//!    `E0277: 'User' doesn't implement Debug` beserta saran menambahkan derive.
//! 2. Ubah `let user2 = User { umur: 28, ..user };` menjadi
//!    `let user2 = User { umur: 28, ..user }; println!("{user:?}");` lalu
//!    perhatikan apakah `user` masih bisa dipakai (untuk `String`, ia terpindah).
//! 3. Beri `#[derive(Default)]` pada struct dan buat `User::default()` — semua
//!    field mendapat nilai default (`String` kosong, angka 0, `bool` false).
//!
//! ## Latihan
//!
//! Buat tuple struct `struct Celsius(f64)` dan `struct Fahrenheit(f64)` beserta
//! fungsi konversi dua arah. Perhatikan bahwa compiler mencegahmu mencampur
//! keduanya — itulah manfaat newtype.
//!
//! ## Kesalahan umum
//!
//! Lupa `mut` pada variabel struct:
//!
//! ```text
//! let user = User { umur: 27, .. };
//! user.umur = 28;   // error[E0594]: cannot assign ... as immutable
//! ```
//!
//! Perbaikan: `let mut user = ...`. Jadi `mut` diperlukan bahkan untuk mengubah
//! satu field, karena seluruh struct adalah satu nilai.

/// Struct bernama dengan tiga field bertipe berbeda.
#[derive(Debug, Clone, PartialEq)]
struct User {
    nama: String,
    umur: u32,
    aktif: bool,
}

/// Tuple struct: memberi nama tipe pada nilai primitif.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Meter(f64);

/// Unit struct: tidak menyimpan data apa pun.
#[derive(Debug)]
struct Penanda;

fn main() {
    let user = User {
        nama: String::from("Ana"),
        umur: 27,
        aktif: true,
    };
    println!("user        : {user:?}");
    println!("nama        : {}", user.nama);

    // Update syntax: ambil `nama` dan `aktif` dari `user`.
    // Perhatikan: field `nama` di-*clone* di sini hanya agar contoh tetap bisa
    // mencetak `user` sebelumnya. Tanpa clone, `nama` akan dipindahkan.
    let user2 = User {
        umur: 28,
        ..user.clone()
    };
    println!("user2       : {user2:?}");

    // Tuple struct diakses dengan indeks.
    let jarak = Meter(1_500.0);
    println!("jarak       : {} m", jarak.0);

    // PartialEq dari derive memungkinkan perbandingan ==.
    let unit = Penanda;
    println!("penanda     : {unit:?}");
    let a = Meter(2.0);
    let b = Meter(2.0);
    println!("sama?       : {}", a == b);
}
