//! # Lesson 07.02 — Modul di file terpisah
//!
//! **Difficulty:** Menengah · **Fase:** 07-modules-and-crates
//! **Konsep:** `mod nama;` + `nama.rs`, pohon modul, `pub use`
//! **Prasyarat:** `modules1`
//! **Jalankan:** `cargo run --example modules2`
//! **Hasil belajar:** kamu bisa memecah program ke beberapa file tanpa membuat
//! package baru, dan tahu di mana compiler mencari file modul.
//!
//! ## Penjelasan
//!
//! Ketika kamu menulis `mod bentuk;` compiler mencari, relatif terhadap file
//! tempat deklarasi itu berada:
//!
//! ```text
//! 07-modules-and-crates/examples/modules2/
//! ├── main.rs      <- crate root: mod bentuk; mod laporan;
//! ├── bentuk.rs    <- isi modul `bentuk`
//! └── laporan.rs   <- isi modul `laporan`
//! ```
//!
//! `main.rs` adalah **crate root**. Semua path absolut dimulai dari
//! `crate::`. Di dalam `laporan.rs`, `crate::bentuk::Persegi` dan
//! `super::` sama-sama valid; `super` di sini menunjuk crate root karena
//! `laporan` adalah modul level teratas.
//!
//! Gaya modern: `nama.rs` di samping root. Gaya lama: `nama/mod.rs`. Keduanya
//! sah, tapi jangan mencampur untuk modul yang sama.
//!
//! `pub use` melakukan *re-export*: nama dipindahkan ke tempat lain sehingga
//! pemakai tidak perlu tahu struktur internal. Ini teknik penting untuk API
//! library yang rapi (`pub use bentuk::Persegi;`).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! persegi     : luas 16, keliling 16
//! lingkaran   : luas 12.57, keliling 12.57
//! laporan     : 2 bangun, total luas 28.57
//! re-export   : 4x4
//! ```
//!
//! ## Eksperimen
//!
//! 1. Rename `bentuk.rs` menjadi `bentuk/mod.rs` (buat direktori). Semua tetap
//!    jalan — dua gaya penempatan yang setara.
//! 2. Hapus `pub` pada `fn keliling` di `bentuk.rs`. Error `E0603` muncul di
//!    `laporan.rs`, menunjukkan bahwa visibilitas berlaku antar-file modul.
//! 3. Tambahkan `pub use bentuk::Lingkaran as Circle;` di `main.rs` lalu pakai
//!    `Circle::baru(2.0)` — alias re-export.
//!
//! ## Latihan
//!
//! Pecah program kalkulator sederhana menjadi tiga modul: `operasi` (fungsi
//! hitung), `parse` (membaca input), dan `tampilan` (format output). `main.rs`
//! hanya menyusun alurnya.
//!
//! ## Kesalahan umum
//!
//! Menaruh file modul di direktori yang salah, mis. `src/bentuk.rs` padahal
//! deklarasi `mod bentuk;` ada di `examples/modules2/main.rs`. Gejalanya
//! `error[E0583]: file not found for module 'bentuk'` beserta daftar lokasi yang
//! dicoba compiler. Baca daftar itu — ia menunjukkan tempat yang benar.

// Deklarasi modul: compiler mencari bentuk.rs dan laporan.rs di direktori file ini.
mod bentuk;
mod laporan;

// Re-export: nama tersedia sebagai `crate::Persegi` juga.
pub use bentuk::Persegi;

fn main() {
    let p = Persegi::baru(4.0);
    println!("persegi     : luas {}, keliling {}", p.luas(), p.keliling());

    let l = bentuk::Lingkaran::baru(2.0);
    println!(
        "lingkaran   : luas {:.2}, keliling {:.2}",
        l.luas(),
        l.keliling()
    );

    // Modul `laporan` memakai `crate::bentuk`.
    println!("{}", laporan::ringkas(&[p.luas(), l.luas()]));

    println!("re-export   : {}x{}", p.sisi(), p.sisi());
}
