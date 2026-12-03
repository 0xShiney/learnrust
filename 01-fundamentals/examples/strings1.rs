//! # Lesson 01.06 — `String` dan `&str`
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** string literal, `String`, `&str`, UTF-8, `&`, `push_str`
//! **Prasyarat:** `types2`
//! **Jalankan:** `cargo run --example strings1`
//! **Hasil belajar:** kamu bisa membedakan `String` (memiliki data, bisa
//! bertambah) dari `&str` (meminjam teks), dan tahu kenapa `&` muncul di
//! parameter fungsi.
//!
//! ## Penjelasan
//!
//! Rust punya dua tipe teks utama:
//!
//! - `&str` — *string slice*: referensi ke teks UTF-8 milik orang lain. Tidak
//!   bisa diubah, ukurannya tetap (pointer + panjang). String literal
//!   `"halo"` bertipe `&'static str` karena disimpan di dalam binary.
//! - `String` — teks yang datanya kita miliki, tersimpan di heap, bisa
//!   ditambah/diubah.
//!
//! Konversi: `String::from(&str)` atau `"x".to_string()` membuat `String`;
//! `&string` (deref coercion) memberi `&str` saat memanggil fungsi.
//!
//! Sebagai aturan praktis untuk parameter fungsi: terima `&str`, bukan
//! `&String`. Pemanggil yang punya `String` bisa meminjamkannya sebagai `&str`,
//! tapi tidak sebaliknya.
//!
//! String di Rust selalu UTF-8 valid dan **tidak bisa diindeks** dengan `[0]`.
//! Gunakan `.chars().nth(i)`, `.bytes()`, atau slicing `&s[a..b]` yang harus
//! berada di batas karakter.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! literal      : Rust
//! dimiliki     : Rust
//! setelah push : Rust itu asyik
//! panjang byte : 15
//! jumlah char  : 15
//! huruf        : R u s t
//! uppercase    : RUST
//! slice        : itu
//! terbalik     : kisa ati tsuR
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan `println!("{}", &dimiliki[0..2]);`. Hasilnya `Ru` — dua **byte**
//!    pertama. Sekarang coba `&dimiliki[8..10]` pada string yang berisi karakter
//!    multi-byte (mis. "é") dan siap-siap panic: `byte index is not a char
//!    boundary`. Itu alasan Rust melarang indexing bebas pada `String`.
//! 2. Ganti parameter `sapa` menjadi `String` lalu panggil dengan
//!    `sapa(&dimiliki)`. Muncul `E0308: expected 'String', found '&String'`.
//!    Ini contoh kenapa `&str` lebih fleksibel.
//! 3. Tambahkan `println!("{}", "halo".len());` dan bandingkan dengan
//!    `"halo".chars().count()`. Untuk teks ASCII hasilnya sama; untuk "ꦫ"
//!    hasilnya 3 vs 1.
//!
//! ## Latihan
//!
//! Buat fungsi `balik_teks(&str) -> String` yang membalik teks **per karakter**
//! (bukan per byte). Solusi: `exercises/beginner/solutions/ex_basics2.rs`.
//!
//! ## Kesalahan umum
//!
//! Mencoba mengubah string literal:
//!
//! ```text
//! let mut s = "halo";
//! s.push_str(" dunia"); // error[E0596]: cannot borrow `s` as mutable
//! ```
//!
//! `s` adalah `&str` — referensi ke data read-only. Perbaikan:
//! `let mut s = String::from("halo");` lalu `push_str` bekerja.

/// Parameter memakai `&str` supaya bisa menerima `String` (lewat `&`) maupun
/// literal. Ini konvensi idiomatik Rust.
fn sapa(nama: &str) -> String {
    // `format!` membuat String baru tanpa mengambil ownership argumen.
    format!("Halo, {nama}")
}

fn main() {
    // String literal: &'static str, disimpan di binary.
    let literal = "Rust";
    println!("literal      : {literal}");

    // String: data dimiliki, di heap, bisa tumbuh.
    let mut dimiliki = String::from(literal);
    println!("dimiliki     : {dimiliki}");

    dimiliki.push_str(" itu asyik");
    println!("setelah push : {dimiliki}");

    // `.len()` = jumlah byte UTF-8, `.chars().count()` = jumlah karakter.
    println!("panjang byte : {}", dimiliki.len());
    println!("jumlah char  : {}", dimiliki.chars().count());

    // Mengumpulkan karakter menjadi Vec<String> lalu digabung dengan spasi.
    let huruf = "Rust"
        .chars()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    println!("huruf        : {huruf}");
    println!("uppercase    : {}", "Rust".to_uppercase());

    // Slicing harus di batas karakter. "Rust itu asyik"[5..8] = "itu".
    let potongan = &dimiliki[5..8];
    println!("slice        : {potongan}");

    // `chars().rev()` membalik per karakter, `collect` menyusun String baru.
    let terbalik: String = dimiliki.chars().rev().collect();
    println!("terbalik     : {terbalik}");

    // Fungsi menerima &str; String dipinjam otomatis lewat deref coercion.
    println!("sapa         : {}", sapa(&dimiliki));
}
