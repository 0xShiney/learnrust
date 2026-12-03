//! # Lesson 07.03 — Library crate vs binary crate
//!
//! **Difficulty:** Menengah · **Fase:** 07-modules-and-crates
//! **Konsep:** `src/lib.rs`, `src/main.rs`, memakai crate sendiri, `use`
//! **Prasyarat:** `modules2`
//! **Jalankan:** `cargo run --example modules3`
//! **Hasil belajar:** kamu bisa memakai library milik package sendiri dari
//! example/binary lain, dan tahu kenapa logika sebaiknya ditaruh di library.
//!
//! ## Penjelasan
//!
//! Satu package bisa berisi **dua crate**:
//!
//! - `src/lib.rs` → library crate, nama crate = nama package dengan `-` menjadi
//!   `_` (di sini `rust_learning_lab`).
//! - `src/main.rs` → binary crate untuk program yang dijalankan.
//!
//! Binary dan example bisa `use rust_learning_lab::...` seperti memakai crate
//! eksternal, karena **memang** crate terpisah.
//!
//! Keuntungan memindahkan logika ke library:
//!
//! 1. Bisa dites tanpa menjalankan program (`cargo test` menguji lib lebih cepat
//!    dan lebih terisolasi).
//! 2. Bisa dipakai ulang oleh beberapa binary (`src/bin/*.rs`, example, proyek).
//! 3. `main.rs` menjadi tipis: hanya parsing argumen dan pemanggilan fungsi.
//!
//! Repo ini mencontohkannya: modul `text` dan `math` di `src/` dipakai oleh
//! example ini, oleh integration test, dan oleh `projects/03-word-counter`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! versi lib   : 0.1.0
//! kata        : 3
//! slug        : belajar-rust-cepat
//! frekuensi   : Some(("itu", 2))
//! bagi        : Ok(5)
//! bagi nol    : pembagian dengan nol tidak terdefinisi
//! gcd         : 6
//! sapaan      : Halo, Rustacean!
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `version` di `Cargo.toml` menjadi `0.2.0`, jalankan ulang, dan lihat
//!    `versi lib` berubah. `VERSION` memakai `env!("CARGO_PKG_VERSION")`.
//! 2. Tambahkan modul baru `src/waktu.rs` dengan `pub fn sekarang_tahun()`, lalu
//!    daftarkan `pub mod waktu;` di `src/lib.rs` dan gunakan dari sini.
//! 3. Jalankan `cargo doc --no-deps --open` dan cari halaman `text::slugify`.
//!    Komentar `///` yang kamu tulis di `src/text.rs` menjadi dokumentasi.
//!
//! ## Latihan
//!
//! Pindahkan satu fungsi dari project pilihanmu (`projects/01-cli-calculator`)
//! ke `src/lib.rs` sebagai modul baru, lalu panggil dari example ini dan dari
//! binary proyek. Pastikan `cargo test` tetap hijau.
//!
//! ## Kesalahan umum
//!
//! Menulis `use crate::text::...` di dalam **example**. `crate::` menunjuk crate
//! example itu sendiri (`modules3`), bukan library. Error `E0433: failed to
//! resolve: could not find 'text' in the crate root`. Gunakan nama crate library:
//! `use rust_learning_lab::text::...`.

use rust_learning_lab::VERSION;
use rust_learning_lab::greeting;
use rust_learning_lab::math::{gcd, safe_div};
use rust_learning_lab::text::{slugify, word_count, word_frequencies};

fn main() {
    println!("versi lib   : {VERSION}");

    let kalimat = "Belajar Rust cepat";
    println!("kata        : {}", word_count(kalimat));
    println!("slug        : {}", slugify(kalimat));

    // HashMap tidak terurut; urutkan agar output stabil.
    let mut frek: Vec<(String, usize)> = word_frequencies("rust itu cepat, rust itu aman")
        .into_iter()
        .collect();
    frek.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let teratas = frek.first().map(|(k, v)| (k.as_str(), *v));
    println!("frekuensi   : {teratas:?}");

    println!("bagi        : {:?}", safe_div(10, 2));
    println!(
        "bagi nol    : {}",
        safe_div(10, 0).unwrap_err() // Err pasti terjadi di sini
    );

    println!("gcd         : {}", gcd(48, 18));
    println!("sapaan      : {}", greeting("Rustacean"));
}
