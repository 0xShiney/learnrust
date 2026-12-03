//! # Lesson 01.01 — Program Rust pertama
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** `fn main`, `println!`, `format!`, string literal
//! **Prasyarat:** fase 00 (toolchain terpasang)
//! **Jalankan:** `cargo run --example hello1`
//! **Hasil belajar:** kamu bisa menulis, meng-compile, dan menjalankan program
//! Rust sendiri, serta tahu bedanya `println!` dan `format!`.
//!
//! ## Penjelasan
//!
//! Setiap *binary crate* Rust mulai eksekusi dari `fn main()`. Tidak ada class,
//! tidak ada `public static void main`, tidak ada file wajib lain.
//!
//! `println!` adalah **macro**, bukan fungsi — perhatikan tanda `!`. Macro
//! `println!` menulis ke stdout dan otomatis menambahkan newline. `format!`
//! menghasilkan `String` tanpa mencetak apa pun.
//!
//! Di dalam string format, `{}` adalah placeholder yang diisi argumen
//! berikutnya, sedangkan `{nama}` (inline) mengambil variabel langsung dari
//! scope sekitar. Ini fitur yang dipakai terus-menerus sepanjang repo ini.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! Halo, Rust!
//! 2 + 2 = 4
//! Selamat datang di rust-learning-lab
//! Halo, Rust! (dari format!)
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan `println!("Versi: {}", env!("CARGO_PKG_VERSION"));` lalu
//!    jalankan. `env!` membaca environment saat **compile-time**, jadi nilainya
//!    ikut berubah bila versi di `Cargo.toml` diubah. Ini bukan `std::env::var`.
//! 2. Ganti `{}` pada baris terakhir menjadi `{:?}`. Kamu akan tetap mendapat
//!    output yang sama karena `String` mengimplementasikan `Debug`; coba juga
//!    `{:#?}` untuk melihat format "pretty".
//! 3. Ubah `2 + 2` menjadi `2 / 3` dan amati hasilnya `0`, bukan `0.666...`.
//!    Itu integer division; float baru dipakai jika salah satu operan bertipe
//!    `f64`.
//!
//! ## Latihan
//!
//! Buat program yang mencetak nama kamu, tahun sekarang, dan hasil
//! `tahun - 2000` dalam satu blok `println!` yang memakai minimal tiga
//! placeholder. Solusi: `exercises/beginner/solutions/ex_basics1.rs`.
//!
//! ## Kesalahan umum
//!
//! Lupa tanda `!`: menulis `println("halo")` menghasilkan
//! `error[E0423]: expected function, found macro 'println'`. Perbaikannya:
//! tambahkan `!` → `println!("halo")`.
//!
//! Kesalahan lain: memakai placeholder `{}` tanpa argumen. Compiler akan
//! menolak dengan `error: 1 positional argument in format string, but no
//! arguments were given`, dan ini terjadi saat compile-time, bukan saat run.

fn main() {
    // Macro `println!` mencetak ke stdout + newline.
    println!("Halo, Rust!");

    // Ekspresi aritmetika dievaluasi lebih dulu, lalu disisipkan ke `{}`.
    println!("2 + 2 = {}", 2 + 2);

    // Inline placeholder: nama variabel dipakai langsung di dalam string.
    let lab = "rust-learning-lab";
    println!("Selamat datang di {lab}");

    // `format!` mengembalikan String. Tanpa `println!`, hasilnya tidak tampil.
    let sapaan = format!("Halo, {}!", "Rust");
    println!("{sapaan} (dari format!)");
}
