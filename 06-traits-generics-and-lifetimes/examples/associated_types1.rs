//! # Lesson 06.06 — Associated type
//!
//! **Difficulty:** Lanjutan · **Fase:** 06-traits-generics-and-lifetimes
//! **Konsep:** `type Item`, perbedaan associated type vs generic parameter, `Iterator`
//! **Prasyarat:** `trait_objects1`
//! **Jalankan:** `cargo run --example associated_types1`
//! **Hasil belajar:** kamu bisa memakai dan mendefinisikan associated type, serta
//! menjelaskan kenapa `Iterator` memakainya alih-alih `<T>`.
//!
//! ## Penjelasan
//!
//! Associated type adalah "placeholder tipe" milik implementasi:
//!
//! ```text
//! trait Wadah {
//!     type Isi;
//!     fn ambil(&self) -> Self::Isi;
//! }
//! ```
//!
//! Setiap implementasi menentukan `Isi`-nya sendiri, dan hanya boleh **satu**.
//! Itu perbedaan utamanya dengan generic parameter:
//!
//! | | Associated type | Generic parameter |
//! | --- | --- | --- |
//! | Jumlah per implementasi | satu | boleh banyak |
//! | Ditulis pemanggil? | tidak | ya |
//! | Contoh | `Iterator::Item` | `From<T>` |
//!
//! `Iterator` memakai associated type karena satu tipe iterator hanya
//! menghasilkan satu jenis item. Dengan generic, `for x in data` akan ambigu
//! (iterator mana yang dimaksud?) sehingga harus selalu menulis tipe secara
//! eksplisit. Associated type membuat `for` bekerja tanpa anotasi.
//!
//! Associated type juga bisa punya bound: `type Item: Display;`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! isi kotak : "buku"
//! jumlah    : 3
//! iterator  : [1, 10, 100]
//! generik   : 1/satu
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `trait Wadah { type Isi; }` menjadi `trait Wadah<T> { fn ambil(&self) -> T; }`
//!    dan implementasikan `Wadah<String>` **serta** `Wadah<i32>` untuk `Kotak`.
//!    Keduanya boleh ada — sesuatu yang mustahil dengan associated type.
//! 2. Tambahkan bound `type Isi: std::fmt::Display;` lalu implementasikan untuk
//!    tipe yang tidak `Display` (mis. struct kosong). Compiler menolak.
//! 3. Buat `struct Hitungan(u32)` yang mengimplementasikan `Iterator` secara
//!    manual (bukan dengan `impl Iterator`), lengkap dengan `next()`.
//!
//! ## Latihan
//!
//! Buat trait `Penyimpanan { type Nilai; fn simpan(&mut self, v: Self::Nilai); fn semua(&self) -> &[Self::Nilai]; }`
//! dengan dua implementasi: `MemoriString` dan `MemoriAngka`.
//!
//! ## Kesalahan umum
//!
//! Menulis `fn f() -> impl Iterator` lalu mencoba menyebut `Item` di signature:
//! `fn f() -> impl Iterator<Item = i32>` sudah benar, tapi menulis
//! `impl Iterator` lalu membandingkan `Item` tanpa menyebutkannya akan membuat
//! compiler tidak tahu tipe item. Selalu sebutkan `Item = ...` pada `impl Trait`
//! di posisi return.

use std::fmt::Display;

/// Trait dengan associated type.
trait Wadah {
    type Isi: Display;

    fn ambil(&self) -> &Self::Isi;
}

struct Kotak<T> {
    isi: T,
}

impl<T: Display> Wadah for Kotak<T> {
    // Setiap implementasi memilih tipe `Isi` sendiri.
    type Isi = T;

    fn ambil(&self) -> &T {
        &self.isi
    }
}

/// Generic parameter: satu tipe bisa punya banyak implementasi.
trait Pasangan<A, B> {
    fn pertama(&self) -> &A;
    fn kedua(&self) -> &B;
}

struct Dua<A, B> {
    a: A,
    b: B,
}

impl<A, B> Pasangan<A, B> for Dua<A, B> {
    fn pertama(&self) -> &A {
        &self.a
    }
    fn kedua(&self) -> &B {
        &self.b
    }
}

/// Iterator manual: memakai associated type `Item` dari trait `Iterator`.
struct Hitungan {
    sisa: u32,
    nilai: i32,
}

impl Iterator for Hitungan {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.sisa == 0 {
            return None;
        }
        self.sisa -= 1;
        let hasil = self.nilai;
        self.nilai *= 10;
        Some(hasil)
    }
}

fn main() {
    // `T` disimpulkan sebagai &str, `Isi` = &str.
    let k = Kotak { isi: "buku" };
    println!("isi kotak : {:?}", k.ambil());

    let angka = Kotak { isi: 3 };
    println!("jumlah    : {}", angka.ambil());

    // Iterator manual dipakai oleh `for` dan adapter standar.
    let hasil: Vec<i32> = Hitungan { sisa: 3, nilai: 1 }.collect();
    println!("iterator  : {hasil:?}");

    // Generic parameter: satu tipe, dua nilai berbentuk berbeda.
    let d = Dua { a: 1, b: "satu" };
    println!("generik   : {}/{}", d.pertama(), d.kedua());
}
