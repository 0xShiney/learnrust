//! # Lesson 02.08 — Slice untuk array dan `Vec` (`&[T]`)
//!
//! **Difficulty:** Menengah · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** `&[T]`, `&mut [T]`, pola parameter generik, sub-slice
//! **Prasyarat:** `slices1`
//! **Jalankan:** `cargo run --example slices2`
//! **Hasil belajar:** kamu bisa menulis satu fungsi yang menerima array, `Vec`,
//! maupun sub-bagiannya tanpa generic.
//!
//! ## Penjelasan
//!
//! `&[T]` adalah slice: referensi ke deretan elemen bertipe `T` yang dimiliki
//! orang lain. Ini tipe parameter paling fleksibel untuk "kumpulan data":
//!
//! ```text
//! fn jumlah(data: &[i32]) -> i32
//! ```
//!
//! Fungsi itu bisa dipanggil dengan:
//!
//! - array: `jumlah(&[1, 2, 3])` atau `jumlah(&arr)`
//! - `Vec`: `jumlah(&v)`
//! - sub-slice: `jumlah(&v[1..3])`
//! - literal kosong: `jumlah(&[])`
//!
//! Kalau kamu menulis `&Vec<i32>`, pemanggil dengan array harus mengalokasi
//! `Vec` dulu. `&[T]` menghindari itu.
//!
//! Untuk mengubah isi, gunakan `&mut [T]`. Untuk menerima tipe apa pun yang bisa
//! diiterasi, gunakan `impl IntoIterator<Item = i32>` (fase 06).
//!
//! Panjang slice diketahui saat runtime, jadi ia menyimpan panjang di samping
//! pointer. Itu sebabnya `&[T]` adalah "fat pointer" (16 byte pada 64-bit).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! dari array  : 6
//! dari Vec    : 60
//! sub-slice   : 5
//! slice kosong: 0
//! rata-rata   : 2.50
//! setelah kali 2: [2, 4, 6, 8]
//! sebagian     : [1, 4, 6, 4, 5]
//! dibagi 3 bagian: [[1, 2], [3, 4], [5]]
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti parameter `jumlah` menjadi `&Vec<i32>` lalu panggil dengan
//!    `jumlah(&[1, 2, 3])`. Error `E0308` menjelaskan array bukan `Vec`.
//!    Kembalikan ke `&[i32]` dan keduanya bekerja.
//! 2. Tambahkan `fn nolkan(data: &mut [i32])` dan panggil pada `&mut v[1..3]`.
//!    Hanya sebagian `Vec` yang berubah.
//! 3. Cetak `std::mem::size_of::<&[i32]>()` (16) dan bandingkan dengan
//!    `size_of::<&i32>()` (8).
//!
//! ## Latihan
//!
//! Tulis `fn maksimum(data: &[i32]) -> Option<i32>` yang mengembalikan `None`
//! untuk slice kosong, lalu uji dengan array, `Vec`, dan sub-slice.
//!
//! ## Kesalahan umum
//!
//! Menulis `fn jumlah(data: [i32])` tanpa `&`. Slice "telanjang" `[i32]` adalah
//! *unsized type*: ukurannya tidak diketahui compile-time sehingga tidak bisa
//! menjadi parameter bernilai. Error: `the size for values of type '[i32]'
//! cannot be known at compilation time`. Perbaikannya: pinjam, `&[i32]`.

fn jumlah(data: &[i32]) -> i32 {
    data.iter().sum()
}

fn rata_rata(data: &[i32]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }
    // `as f64` diperlukan: pembagian integer akan membuang pecahan.
    Some(data.iter().sum::<i32>() as f64 / data.len() as f64)
}

/// `&mut [i32]` mengizinkan perubahan elemen, tapi bukan panjang.
fn kali_dua(data: &mut [i32]) {
    for nilai in data.iter_mut() {
        *nilai *= 2;
    }
}

/// Memecah slice menjadi beberapa bagian berukuran tetap.
fn bagi_bagian(data: &[i32], ukuran: usize) -> Vec<Vec<i32>> {
    data.chunks(ukuran).map(|c| c.to_vec()).collect()
}

fn main() {
    // Array di stack, dipinjam sebagai slice.
    let arr = [1, 2, 3];
    println!("dari array  : {}", jumlah(&arr));

    // Vec, juga dipinjam sebagai slice.
    let v = vec![10, 20, 30];
    println!("dari Vec    : {}", jumlah(&v));

    // Sub-slice: hanya sebagian data.
    println!("sub-slice   : {}", jumlah(&v[1..3]));

    // Literal slice kosong bertipe &[i32].
    println!("slice kosong: {}", jumlah(&[]));

    println!(
        "rata-rata   : {:.2}",
        rata_rata(&[1, 2, 3, 4]).unwrap_or_default()
    );

    // Mutasi lewat &mut [i32] pada seluruh Vec.
    let mut angka = vec![1, 2, 3, 4];
    kali_dua(&mut angka);
    println!("setelah kali 2: {angka:?}");

    // Hanya bagian tengah yang diubah.
    let mut lain = vec![1, 2, 3, 4, 5];
    kali_dua(&mut lain[1..3]);
    println!("sebagian     : {lain:?}");

    println!("dibagi 3 bagian: {:?}", bagi_bagian(&[1, 2, 3, 4, 5], 2));
}
