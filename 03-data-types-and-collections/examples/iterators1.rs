//! # Lesson 03.04 — Iterator: `iter`, `iter_mut`, `into_iter`
//!
//! **Difficulty:** Menengah · **Fase:** 03-data-types-and-collections
//! **Konsep:** tiga cara iterasi, `map`, `filter`, `collect`, lazy
//! **Prasyarat:** `vec1`
//! **Jalankan:** `cargo run --example iterators1`
//! **Hasil belajar:** kamu bisa memilih iterator yang tepat dan menjelaskan
//! kenapa iterator Rust tidak lebih lambat dari loop manual (zero-cost).
//!
//! ## Penjelasan
//!
//! Tiga pintu masuk, dengan perbedaan kepemilikan:
//!
//! | Method | Item | Efek pada koleksi |
//! | --- | --- | --- |
//! | `.iter()` | `&T` | meminjam, koleksi tetap utuh |
//! | `.iter_mut()` | `&mut T` | bisa mengubah elemen |
//! | `.into_iter()` | `T` | mengonsumsi, koleksi tidak bisa dipakai lagi |
//!
//! `for x in &v` setara `v.iter()`, `for x in &mut v` setara `v.iter_mut()`,
//! dan `for x in v` setara `v.into_iter()`.
//!
//! **Iterator itu lazy.** `v.iter().map(|x| x * 2)` tidak melakukan apa pun
//! sampai ada yang "menarik" nilainya (`collect`, `for`, `sum`, `count`, ...).
//! Karena itu `map` tanpa konsumen menghasilkan peringatan
//! `unused_must_use` dan tidak ada efek samping.
//!
//! `collect()` butuh tahu tipe tujuan; tulis anotasi atau turbofish:
//! `collect::<Vec<_>>()`.
//!
//! Rantai `map`/`filter` dikompilasi menjadi loop biasa tanpa alokasi
//! perantara — inilah zero-cost abstraction.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! iter      : [1, 2, 3]
//! into_iter : [2, 4, 6]
//! filter    : [4, 6]
//! nama upper: ["ANA", "BUDI"]
//! pasangan  : [("a", 1), ("b", 2)]
//! iter_mut  : [10, 20, 30]
//! lazy count: 2
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `let _ =` pada baris yang memanggil `map` tanpa konsumen, lalu lihat
//!    warning `unused Map that must be used`. Ini membuktikan sifat lazy.
//! 2. Ganti `into_iter()` menjadi `iter()` pada bagian `into_iter`. Tipe item
//!    menjadi `&i32` sehingga `x * 2` perlu `*x` (atau `x * 2` bekerja karena
//!    `&i32` mendukung `Mul<i32>`… coba dan lihat pesan compiler).
//! 3. Tambahkan `.filter(|x| **x > 0)` pada `iter_mut` — perhatikan dua deref:
//!    `iter_mut` memberi `&mut &mut i32` pada `filter` yang menerima `&&mut i32`.
//!
//! ## Latihan
//!
//! Diberikan `Vec<String>` berisi nama, hasilkan `Vec<String>` berisi nama yang
//! panjangnya > 3 huruf, sudah di-trim dan di-uppercase, urut abjad. Kerjakan
//! seluruhnya dalam satu rantai iterator.
//!
//! ## Kesalahan umum
//!
//! Menulis `for i in 0..v.len() { println!("{}", v[i]); }` padahal cukup
//! `for x in &v { println!("{x}"); }`. Versi indeks lebih lambat (ada bounds
//! check per akses) dan lebih mudah salah. Iterasi langsung juga lebih aman
//! karena tidak mungkin keluar batas.

fn main() {
    let angka = vec![1, 2, 3];

    // iter(): meminjam, tipe item &i32. `copied()` mengubahnya jadi i32.
    let dipinjam: Vec<i32> = angka.to_vec();
    println!("iter      : {dipinjam:?}");

    // into_iter(): mengonsumsi. Setelah ini `angka` tidak bisa dipakai.
    let digandakan: Vec<i32> = angka.into_iter().map(|x| x * 2).collect();
    println!("into_iter : {digandakan:?}");

    // filter + closure yang menangkap variabel luar (hanya membaca).
    let batas = 2;
    let besar: Vec<i32> = digandakan.iter().copied().filter(|&x| x > batas).collect();
    println!("filter    : {besar:?}");

    // map pada &str menghasilkan String.
    let nama = ["ana", "budi"];
    let upper: Vec<String> = nama.iter().map(|n| n.to_uppercase()).collect();
    println!("nama upper: {upper:?}");

    // zip menggabungkan dua iterator; berhenti di yang lebih pendek.
    let kunci = ["a", "b", "c"];
    let nilai = [1, 2];
    let pasangan: Vec<(&str, i32)> = kunci.iter().copied().zip(nilai).collect();
    println!("pasangan  : {pasangan:?}");

    // iter_mut(): mengubah elemen di tempat, tanpa alokasi.
    let mut skor = vec![1, 2, 3];
    for s in skor.iter_mut() {
        *s *= 10;
    }
    println!("iter_mut  : {skor:?}");

    // Iterator itu lazy: baris berikut tidak melakukan pekerjaan apa pun.
    let _tidak_dijalankan = skor.iter().map(|x| x * 1_000_000);

    // Baru ketika ada konsumen (`count`) pekerjaannya dieksekusi.
    let jumlah = skor.iter().filter(|&&x| x >= 20).count();
    println!("lazy count: {jumlah}");
}
