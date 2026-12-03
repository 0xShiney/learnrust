//! # Lesson 01.02 — Variabel dan immutability
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** `let`, immutability default, tipe dasar, numeric literal
//! **Prasyarat:** `hello1`
//! **Jalankan:** `cargo run --example variables1`
//! **Hasil belajar:** kamu paham bahwa binding di Rust immutable secara default,
//! dan tahu kapan memakai `mut`.
//!
//! ## Penjelasan
//!
//! Variabel dibuat dengan `let`. Berbeda dengan banyak bahasa lain, binding
//! **tidak bisa diubah** setelah dibuat. Ini bukan sekadar gaya penulisan:
//! compiler memakai informasi itu untuk optimasi dan untuk mencegah bug.
//!
//! Kalau memang perlu diubah, tulis `let mut`. Kata `mut` adalah janji eksplisit
//! ke pembaca kode: "nilai ini akan berubah".
//!
//! Literal angka boleh memakai `_` sebagai pemisah supaya mudah dibaca.
//! Tipe default untuk integer adalah `i32`, untuk float `f64`, dan untuk teks
//! ber-quote ganda adalah `&str`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! Nama        : Siti
//! Umur        : 27
//! Tinggi      : 1.68 m
//! Total langkah: 3500
//! Langkah hari ini: 4200
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `mut` pada baris `langkah_hari_ini`, jalankan. Compiler menolak
//!    dengan `error[E0384]: cannot assign twice to immutable variable`. Itu
//!    bukan bug, itu compiler mencegah perubahan tak sengaja.
//! 2. Ganti tipe `umur` menjadi `u8` lalu isi `300`. Muncul
//!    `error: literal out of range for 'u8'` — Rust menolak di compile-time,
//!    bukan membungkus nilainya diam-diam seperti C.
//! 3. Ubah `1_000` menjadi `1000`, `1000.0` dan bandingkan. Tipe hasil inference
//!    berubah: `i32`, `i32`, lalu `f64`.
//!
//! ## Latihan
//!
//! Buat tiga variabel: `nama_barang` (teks), `jumlah` (integer), dan
//! `harga_satuan` (float). Cetak total harga dengan format dua desimal
//! (`{:.2}`). Karena satu variabel harus berubah saat total dihitung, tentukan
//! sendiri mana yang butuh `mut` dan jelaskan alasannya di komentar.
//!
//! ## Kesalahan umum
//!
//! Menulis `int`, `string`, atau `float` sebagai tipe. Rust memakai nama tipe
//! yang spesifik: `i32`, `u8`, `f64`, `String`. Error-nya
//! `error[E0412]: cannot find type 'string' in this scope` — sering karena salah
//! kapitalisasi: `String` (kapital) adalah tipe, `&str` (dengan ampersand)
//! adalah slice string.

fn main() {
    // Tanpa `mut`: nilai tidak boleh diubah setelah diinisialisasi.
    let nama = "Siti";
    let umur: i32 = 27;

    // Tipe float disimpulkan dari literal desimal -> f64.
    let tinggi = 1.68;

    println!("Nama        : {nama}");
    println!("Umur        : {umur}");
    println!("Tinggi      : {tinggi} m");

    // `mut` memberi izin reassignment pada binding yang sama.
    let mut langkah = 3_500;
    println!("Total langkah: {langkah}");

    langkah += 700; // operator gabungan, ekuivalen langkah = langkah + 700
    println!("Langkah hari ini: {langkah}");
}
