//! # Lesson 03.05 — `fold`, `sum`, `enumerate`, dan rantai iterator
//!
//! **Difficulty:** Menengah · **Fase:** 03-data-types-and-collections
//! **Konsep:** konsumen iterator, `fold` sebagai akumulator umum, `scan`, `take`
//! **Prasyarat:** `iterators1`
//! **Jalankan:** `cargo run --example iterators2`
//! **Hasil belajar:** kamu bisa mengganti loop akumulasi dengan `fold`, dan
//! tahu kapan loop biasa lebih jelas.
//!
//! ## Penjelasan
//!
//! Iterator dibagi dua peran:
//!
//! - **Adapter** (lazy): `map`, `filter`, `take`, `skip`, `chain`, `zip`,
//!   `enumerate`, `flat_map`, `rev`.
//! - **Konsumen** (mengeksekusi): `collect`, `sum`, `product`, `count`,
//!   `min`/`max`, `any`/`all`, `find`, `position`, `fold`, `for_each`.
//!
//! `fold(init, |acc, x| ...)` adalah konsumen paling umum: hampir semua
//! akumulasi bisa ditulis dengannya (jumlah, produk, pencarian max, membangun
//! `String`, bahkan `collect`).
//!
//! ```text
//! let jumlah = data.iter().fold(0, |acc, x| acc + x);   // = data.iter().sum()
//! ```
//!
//! `enumerate()` memberi `(index, item)`. `chain()` menyambung dua iterator.
//! `take_while`/`skip_while` berhenti/melewati berdasarkan predikat.
//!
//! Pecah rantai panjang menjadi beberapa variabel bila tujuannya mulai sulit
//! dibaca — keterbacaan lebih penting daripada "satu baris".
//!
//! ## Output yang diharapkan
//!
//! ```text
//! sum        : 15
//! fold       : 15
//! max        : Some(5)
//! any > 4    : true
//! enumerate  : 0=a 1=b 2=c
//! chain      : [1, 2, 3, 4, 5, 6]
//! take_while : [2, 4]
//! flat_map   : 7 karakter
//! fold string: a-b-c
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tulis ulang `max` memakai `fold`:
//!    `data.iter().copied().fold(0, i32::max)` dan bandingkan hasilnya.
//! 2. Ganti `take_while(|x| x % 2 == 0)` menjadi `filter(|x| x % 2 == 0)` dan
//!    perhatikan hasil berbeda: `take_while` **berhenti** di elemen pertama yang
//!    gagal, `filter` melewatinya dan lanjut.
//! 3. Tambahkan `println!("{:?}", data.iter().map(|x| x * 2));` lalu jalankan
//!    program. Yang tampil adalah `Map { iter: ... }`, bukan hasil perkalian —
//!    bukti bahwa adapter belum mengeksekusi apa pun.
//!
//! ## Latihan
//!
//! Hitung rata-rata hanya dari angka genap memakai satu rantai iterator, dan
//! kembalikan `Option<f64>` yang bernilai `None` bila tidak ada angka genap.
//! Solusi: `exercises/beginner/solutions/ex_collections1.rs`.
//!
//! ## Kesalahan umum
//!
//! Lupa bahwa `fold` butuh nilai awal bertipe sama dengan akumulator. Menulis
//! `.fold(0, |acc, x| acc + x)` pada `Vec<f64>` menghasilkan `E0308` karena `0`
//! adalah integer. Gunakan `0.0` atau `0.0_f64`.

fn main() {
    let data = [1, 2, 3, 4, 5];

    // Konsumen sederhana.
    println!("sum        : {}", data.iter().sum::<i32>());

    // fold: versi umum dari sum. `acc` adalah akumulator, `x` item.
    let jumlah = data.iter().sum::<i32>();
    println!("fold       : {jumlah}");

    println!("max        : {:?}", data.iter().max());

    // any/all berhenti di elemen pertama yang menentukan hasil.
    println!("any > 4    : {}", data.iter().any(|&x| x > 4));

    // enumerate memberi pasangan (index, &item).
    print!("enumerate  :");
    for (i, huruf) in ["a", "b", "c"].iter().enumerate() {
        print!(" {i}={huruf}");
    }
    println!();

    // chain menyambung dua iterator dengan tipe item sama.
    let depan = [1, 2, 3];
    let belakang = [4, 5, 6];
    let gabungan: Vec<i32> = depan.iter().chain(belakang.iter()).copied().collect();
    println!("chain      : {gabungan:?}");

    // take_while berhenti pada elemen pertama yang gagal.
    let awal_genap: Vec<i32> = [2, 4, 5, 6]
        .iter()
        .copied()
        .take_while(|x| x % 2 == 0)
        .collect();
    println!("take_while : {awal_genap:?}");

    // flat_map: satu input -> banyak output, lalu diratakan.
    let kata = ["rust", "go", "c"];
    let total_char: usize = kata.iter().map(|s| s.chars().count()).sum();
    println!("flat_map   : {total_char} karakter");

    // fold untuk membangun String.
    let digabung = ["a", "b", "c"].iter().fold(String::new(), |mut acc, x| {
        if !acc.is_empty() {
            acc.push('-');
        }
        acc.push_str(x);
        acc
    });
    println!("fold string: {digabung}");
}
