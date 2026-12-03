//! # Lesson 07.01 — Modul inline dan visibilitas
//!
//! **Difficulty:** Menengah · **Fase:** 07-modules-and-crates
//! **Konsep:** `mod`, `pub`, `pub(crate)`, `super`, `self`, `crate`
//! **Prasyarat:** fase 06
//! **Jalankan:** `cargo run --example modules1`
//! **Hasil belajar:** kamu bisa mengelompokkan kode dalam modul dan mengatur apa
//! yang terlihat dari luar.
//!
//! ## Penjelasan
//!
//! Modul adalah namespace. Ia menentukan di mana item bisa diakses dan dari mana.
//! Path di Rust selalu absolut dari `crate::`, atau relatif dari `self::` (modul
//! ini) dan `super::` (modul induk).
//!
//! Default visibilitas: **private**. Bahkan `fn` di dalam `mod` bersarang tidak
//! terlihat dari induknya, kecuali ditandai `pub`.
//!
//! Dalam satu file, kamu boleh menulis `mod nama { ... }` inline. Bila isinya
//! besar, ganti dengan `mod nama;` dan taruh di file `nama.rs` (lesson
//! `modules2`).
//!
//! `use` membuat alias lokal supaya path panjang tidak ditulis berulang:
//! `use crate::matematika::lanjutan::pangkat;`
//!
//! ## Output yang diharapkan
//!
//! ```text
//! luas        : 12
//! pangkat     : 1024
//! rahasia     : 42
//! internal    : 1
//! nama api    : kalkulator
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `pub` pada `fn luas`. Error `E0603: function 'luas' is private`
//!    muncul saat dipanggil dari `main`. Perhatikan bahwa `main` berada di akar
//!    crate, bukan di dalam modul itu.
//! 2. Ganti `pub(crate)` pada `fn rahasia` menjadi `pub` lalu buat modul lain
//!    yang memanggilnya. Keduanya bekerja di dalam crate ini; perbedaannya
//!    terasa ketika modul ini dipakai crate lain.
//! 3. Tambahkan `use matematika::lanjutan::pangkat as pow;` lalu panggil `pow`.
//!
//! ## Latihan
//!
//! Buat modul `teks` dengan submodul `format` yang berisi `fn judul(&str) -> String`.
//! `judul` harus publik, sementara fungsi helper-nya (`kapitalisasi`) tetap
//! private. Panggil dari `main` dan pastikan compiler menolak memanggil helper.
//!
//! ## Kesalahan umum
//!
//! Mengira `pub` bersifat rekursif. `pub mod a;` membuka modulnya, tapi item di
//! dalamnya tetap private. Setiap item yang perlu diakses dari luar harus diberi
//! `pub` sendiri. Error `E0603` adalah tanda kamu melewatkan satu `pub`.

/// Modul inline dengan submodul.
mod matematika {
    /// Publik: bisa dipakai dari akar crate.
    pub fn luas(lebar: i32, tinggi: i32) -> i32 {
        lebar * tinggi
    }

    /// `pub(crate)`: hanya terlihat di dalam crate ini, tidak untuk crate lain.
    pub(crate) fn rahasia() -> i32 {
        42
    }

    /// Private: hanya bisa dipakai dari dalam modul `matematika`.
    fn internal() -> i32 {
        1
    }

    pub mod lanjutan {
        /// `super::` menunjuk modul induk (`matematika`).
        pub fn pangkat(dasar: i32, eksponen: u32) -> i32 {
            dasar.pow(eksponen)
        }

        /// Memakai item private dari induk — legal karena masih di dalam pohon
        /// modul yang sama.
        pub fn pakai_internal() -> i32 {
            super::internal()
        }
    }
}

fn main() {
    // Path absolut dari akar crate.
    println!("luas        : {}", crate::matematika::luas(3, 4));

    // `use` membuat nama lokal.
    use matematika::lanjutan::pangkat;
    println!("pangkat     : {}", pangkat(2, 10));

    println!("rahasia     : {}", matematika::rahasia());
    println!("internal    : {}", matematika::lanjutan::pakai_internal());

    // Modul `info` mengakses data crate lain lewat `crate::`.
    println!("nama api    : {}", info::nama_api());
}

/// Modul kedua di file yang sama.
mod info {
    pub fn nama_api() -> &'static str {
        // `env!` membaca metadata paket saat compile-time.
        "kalkulator"
    }
}
