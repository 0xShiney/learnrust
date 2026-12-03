//! # Lesson 15.06 — FFI dan layout memori
//!
//! **Difficulty:** Lanjutan · **Fase:** 15-advanced-rust
//! **Konsep:** `extern "C"`, `#[repr(C)]`, `size_of`/`align_of`, `repr(transparent)`
//! **Prasyarat:** `unsafe1`
//! **Jalankan:** `cargo run --example ffi_layout1`
//! **Butuh jaringan?** Tidak. Contoh memanggil fungsi dari libc sistem (`abs`).
//! **Hasil belajar:** kamu bisa mendeklarasikan fungsi C, memanggilnya dengan
//! aman, dan menjelaskan kenapa layout default Rust **tidak** boleh dipakai lintas
//! bahasa.
//!
//! ## Penjelasan
//!
//! Layout struct Rust secara default **tidak dijamin** (compiler boleh mengurutkan
//! ulang field untuk menghemat memori). Untuk FFI atau serialisasi biner, kamu
//! harus memakai `#[repr(C)]` yang mengikuti aturan C.
//!
//! Repr yang sering dipakai:
//!
//! | Repr | Arti |
//! | --- | --- |
//! | default (`Rust`) | urutan field bebas, padding bebas |
//! | `#[repr(C)]` | urutan field tetap, padding mengikuti C |
//! | `#[repr(transparent)]` | layout sama persis dengan satu field (untuk newtype) |
//! | `#[repr(u8)]` / `(i32)` | enum dengan representasi integer tertentu |
//! | `#[repr(packed)]` | tanpa padding (akses field bisa tidak selaras!) |
//!
//! `size_of::<T>()` adalah ukuran termasuk padding; `align_of::<T>()` adalah
//! kesejajaran minimum. Struct `{ u8, u32 }` berukuran 8 byte (bukan 5) karena
//! padding.
//!
//! Deklarasi fungsi C:
//!
//! ```text
//! unsafe extern "C" {
//!     fn abs(i: i32) -> i32;
//! }
//! let x = unsafe { abs(-5) };
//! ```
//!
//! Di Rust 2024, blok `extern` wajib ditandai `unsafe`. Memanggil fungsi C selalu
//! butuh blok unsafe karena compiler tidak bisa memeriksa perilakunya.
//!
//! Untuk proyek nyata, lebih baik memakai crate `*-sys` yang sudah merawat
//! binding daripada menulis sendiri.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! abs(-42)     : 42
//! Rust layout  : size 8, align 4
//! repr(C)      : size 8, align 4
//! repr(u8) enum: size 1
//! transparent  : size 4 (sama seperti u32)
//! nilai        : a=1, b=2
//! field rust   : a=3, b=4
//! padding      : 3 byte
//! ```
//!
//! Ukuran `Rust layout` bisa berbeda antar versi compiler; di banyak versi ia
//! juga 8 byte. Yang dijamin hanya `repr(C)`.
//!
//! ## Eksperimen
//!
//! 1. Ubah `ContohRust { a: u8, b: u32 }` menjadi `{ b: u32, a: u8 }` dan cetak
//!    `size_of` — masih 8, tapi offset field bisa berbeda (tidak dijamin).
//! 2. Tambahkan `#[repr(packed)]` dan coba ambil referensi ke field `b`; compiler
//!    menolak karena referensi ke field tak selaras berbahaya.
//! 3. Panggil `abs` dengan `i32::MIN`; lihat bahwa hasilnya tetap `i32::MIN`
//!    (perilaku C yang tidak terdefinisi secara matematis) — contoh kenapa FFI
//!    butuh kehati-hatian.
//!
//! ## Latihan
//!
//! Buat `#[repr(C)] struct Titik { x: f64, y: f64 }` dan cetak `size_of` serta
//! `align_of`-nya. Lalu buat versi `#[repr(C, packed)]` dan bandingkan ukurannya.
//!
//! ## Kesalahan umum
//!
//! Mengirim pointer ke `String`/`Vec` Rust ke C dan berharap C memahaminya.
//! `String` bukan `char*` (tidak NUL-terminated, ada kapasitas + panjang).
//! Gunakan `CString`/`CStr`, atau serahkan buffer dengan `as_ptr()` + panjang
//! eksplisit, dan jangan lupa bahwa C tidak akan memanggil destructor Rust.

use std::mem::{align_of, size_of};

/// Layout Rust default: urutan field tidak dijamin.
struct ContohRust {
    a: u8,
    b: u32,
}

/// Layout C: urutan field dan padding sesuai aturan C.
#[repr(C)]
struct ContohC {
    a: u8,
    b: u32,
}

/// Enum dengan representasi integer eksplisit (penting untuk FFI/protokol).
#[repr(u8)]
#[allow(dead_code)]
enum Level {
    Rendah = 0,
    Sedang = 1,
    Tinggi = 2,
}

/// Newtype yang dijamin punya layout sama dengan field-nya.
#[repr(transparent)]
struct Milidetik(u32);

// Deklarasi fungsi dari libc. Di Rust 2024, blok extern wajib `unsafe`.
unsafe extern "C" {
    fn abs(i: i32) -> i32;
}

fn main() {
    // SAFETY: `abs` adalah fungsi libc standar dengan kontrak sederhana
    // (menerima i32, mengembalikan nilai absolutnya).
    let hasil = unsafe { abs(-42) };
    println!("abs(-42)     : {hasil}");

    println!(
        "Rust layout  : size {}, align {}",
        size_of::<ContohRust>(),
        align_of::<ContohRust>()
    );
    println!(
        "repr(C)      : size {}, align {}",
        size_of::<ContohC>(),
        align_of::<ContohC>()
    );
    println!("repr(u8) enum: size {}", size_of::<Level>());
    println!(
        "transparent  : size {} (sama seperti u32)",
        size_of::<Milidetik>()
    );

    // Field dibaca lewat instance agar tipenya benar-benar dipakai.
    let contoh = ContohC { a: 1, b: 2 };
    println!("nilai        : a={}, b={}", contoh.a, contoh.b);

    let contoh_rust = ContohRust { a: 3, b: 4 };
    println!("field rust   : a={}, b={}", contoh_rust.a, contoh_rust.b);

    // Padding = ukuran total - ukuran data berguna.
    let berguna = size_of::<u8>() + size_of::<u32>();
    println!("padding      : {} byte", size_of::<ContohC>() - berguna);
}
