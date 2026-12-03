//! # Lesson 06.03 — Trait bound, `where`, dan `impl Trait`
//!
//! **Difficulty:** Menengah · **Fase:** 06-traits-generics-and-lifetimes
//! **Konsep:** multiple bounds, `where` clause, `impl Trait` di argumen & return
//! **Prasyarat:** `traits1`
//! **Jalankan:** `cargo run --example traits2`
//! **Hasil belajar:** kamu bisa memilih antara generic parameter, `where`, dan
//! `impl Trait` sesuai situasi.
//!
//! ## Penjelasan
//!
//! Tiga cara menyatakan "fungsi ini butuh tipe yang punya perilaku X":
//!
//! | Bentuk | Kapan dipakai |
//! | --- | --- |
//! | `fn f<T: Trait>(x: T)` | perlu menyebut `T` lagi (return `T`, dua argumen `T`) |
//! | `fn f<T>(x: T) where T: Trait` | bound banyak atau kompleks |
//! | `fn f(x: impl Trait)` | bound sederhana, `T` tidak perlu disebut |
//!
//! `impl Trait` di **posisi return** berarti "tipe konkret, tapi disembunyikan":
//!
//! ```text
//! fn angka() -> impl Iterator<Item = i32> {
//!     vec![1, 2, 3].into_iter().map(|x| x * 2)
//! }
//! ```
//!
//! Ini berguna saat tipe sebenarnya (rantai iterator) panjang dan tidak penting.
//! Bedanya dengan `dyn Trait`: `impl Trait` tetap statis (satu tipe tersembunyi),
//! `dyn Trait` dinamis (banyak tipe).
//!
//! Multi-bound: `T: Clone + Send + 'static`. Lifetime juga bisa jadi bound.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! jumlah     : 10
//! terbesar   : 5
//! tampil     : a, b
//! genap      : [2, 4]
//! gabungan   : 2-4
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `fn genap(v: &[i32]) -> impl Iterator<Item = i32> + '_` menjadi
//!    `-> impl Iterator<Item = i32>` (hapus `+ '_`). Error `E0700` menjelaskan
//!    bahwa tipe hasil menangkap lifetime dari `v` — tambahkan `+ '_`.
//! 2. Tambahkan bound `+ Clone` pada `tampil` lalu hapus. Kode tetap jalan;
//!    bound yang tidak dipakai hanya membatasi pemanggil tanpa manfaat.
//! 3. Ganti `impl Trait` pada `genap` dengan `Box<dyn Iterator<Item = i32>>`
//!    (perlu `Box::new`). Kode tetap jalan dengan biaya alokasi + vtable.
//!
//! ## Latihan
//!
//! Tulis `fn ambil_genap<T, I>(data: I) -> impl Iterator<Item = T> where I: IntoIterator<Item = T>, T: Copy + std::ops::Rem<Output = T> + PartialEq + From<u8>`.
//! Uji dengan `Vec<i32>` dan `&[i64]`, lalu sederhanakan bila bound-nya terlalu
//! rumit (petunjuk: `num_traits` ada di luar cakupan repo ini).
//!
//! ## Kesalahan umum
//!
//! Menulis `impl Trait` di posisi return untuk fungsi yang mengembalikan beberapa
//! tipe berbeda di cabang `if`:
//!
//! ```text
//! fn f(x: bool) -> impl Bersuara {
//!     if x { Kucing } else { Anjing }   // E0308: dua tipe berbeda
//! }
//! ```
//!
//! `impl Trait` hanya boleh satu tipe konkret. Untuk dua kemungkinan tipe, pakai
//! `Box<dyn Bersuara>`.

use std::fmt::Display;
use std::ops::Add;

/// Generic biasa: `T` disebut dua kali (parameter & return).
fn jumlah<T: Add<Output = T> + Default>(a: T, b: T) -> T {
    a + b
}

/// `where` clause untuk bound yang lebih terbaca.
fn terbesar<T>(data: &[T]) -> Option<T>
where
    T: PartialOrd + Copy,
{
    data.iter()
        .copied()
        .reduce(|a, b| if a > b { a } else { b })
}

/// `impl Trait` di argumen: pemanggil cukup mengirim apa pun yang `Display`.
fn tampil(data: &[impl Display]) -> String {
    data.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// `impl Trait` di return: tipe iterator yang panjang disembunyikan.
/// `+ '_` menghubungkan hasil ke lifetime input `v`.
fn genap(v: &[i32]) -> impl Iterator<Item = i32> + '_ {
    v.iter().copied().filter(|x| x % 2 == 0)
}

fn main() {
    println!("jumlah     : {}", jumlah(4, 6));
    println!("terbesar   : {:?}", terbesar(&[3, 5, 1]));

    let kata = ["a", "b"];
    println!("tampil     : {}", tampil(&kata));

    let hasil: Vec<i32> = genap(&[1, 2, 3, 4]).collect();
    println!("genap      : {hasil:?}");

    // Iterator hasil `impl Trait` bisa langsung dirantai.
    let gabungan = genap(&[1, 2, 4])
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join("-");
    println!("gabungan   : {gabungan}");
}
