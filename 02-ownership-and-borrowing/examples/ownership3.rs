//! # Lesson 02.03 — Mengembalikan nilai owned dari fungsi
//!
//! **Difficulty:** Menengah · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** return value sebagai pemilik baru, move chain, transformasi data
//! **Prasyarat:** `ownership2`
//! **Jalankan:** `cargo run --example ownership3`
//! **Hasil belajar:** kamu bisa merancang fungsi yang memindahkan kepemilikan
//! masuk dan keluar, tanpa `clone()` yang tidak perlu.
//!
//! ## Penjelasan
//!
//! Fungsi yang mengembalikan `String` atau `Vec<T>` memberikan **kepemilikan
//! penuh** kepada pemanggil. Nilai yang tadinya milik fungsi lokal dipindahkan
//! keluar, bukan dibebaskan saat fungsi berakhir.
//!
//! Pola "terima owned → kembalikan owned" disebut *move chain*. Ini cara
//! idiomatik membangun pipeline tanpa menyalin data dan tanpa menulis lifetime:
//!
//! ```text
//! let hasil = rapikan(tandai(baca_data()));
//! ```
//!
//! Alternatif yang lebih murah untuk data besar adalah menerima `&mut` dan
//! mengubah di tempat (in-place). Pilihannya bergantung pada apakah kamu ingin
//! mempertahankan nilai asli (`ownership3`) atau boleh merusaknya.
//!
//! Memakai `.clone()` sebelum memanggil fungsi yang sebenarnya bisa menerima
//! nilai yang dipindahkan adalah pemborosan yang paling sering ditemukan saat
//! review kode Rust.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! data awal    : "  belajar rust  "
//! setelah trim : "belajar rust"
//! setelah upper: "BELAJAR RUST"
//! vec awal     : ["a", "bb", "ccc"]
//! panjang      : [1, 2, 3] (total 6)
//! in-place     : ["A", "BB", "CCC"]
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `rapikan` agar menerima `&mut String` dan mengubah di tempat, lalu
//!    kembalikan `()`. Bandingkan jumlah alokasi yang terjadi (petunjuk: `trim`
//!    versi ini memakai `truncate` dan `drain`).
//! 2. Pisahkan pipeline menjadi tiga variabel antara:
//!    `let a = bersihkan(teks); let b = rapikan(a);`. Perhatikan bahwa setiap
//!    langkah tetap valid karena kepemilikan berpindah maju.
//! 3. Tambahkan `println!` setelah sebuah nilai dipindahkan untuk melihat error
//!    `E0382` lagi, sekarang di dalam pipeline.
//!
//! ## Latihan
//!
//! Buat `fn kata_ke_panjang(kalimat: String) -> Vec<usize>` yang mengonsumsi
//! `String` dan mengembalikan panjang tiap kata, tanpa `.clone()`. Lalu buat
//! versi kedua `fn kata_ke_panjang_ref(kalimat: &str) -> Vec<usize>` dan
//! bandingkan signature-nya.
//!
//! ## Kesalahan umum
//!
//! Mengembalikan referensi ke variabel lokal:
//!
//! ```text
//! fn buat() -> &str { let s = String::from("x"); &s }  // E0597
//! ```
//!
//! `s` dibebaskan di akhir fungsi, jadi referensinya akan menggantung. Perbaikan:
//! kembalikan `String` (owned) — nilainya ikut pindah keluar sehingga tetap
//! hidup di pemanggil.

/// Menerima `String` owned dan mengembalikan `String` owned yang sudah di-trim.
/// `s.trim()` mengembalikan `&str` yang menunjuk ke buffer `s`, jadi kita perlu
/// `to_string()` untuk membuat `String` baru yang bisa dikembalikan.
fn bersihkan(s: String) -> String {
    s.trim().to_string()
}

/// Memakai `mut s` karena kita mengubah variabel lokal, bukan meminjam.
fn rapikan(mut s: String) -> String {
    s.make_ascii_uppercase(); // ubah di tempat, tanpa alokasi baru
    s
}

/// Mengonsumsi `Vec<String>` dan mengembalikan `Vec<usize>`: setiap elemen
/// dipindahkan keluar satu per satu, lalu `Vec` lama dibebaskan.
fn panjang_per_kata(kata: Vec<String>) -> Vec<usize> {
    kata.into_iter().map(|k| k.len()).collect()
}

/// Versi in-place: mengubah isi slice tanpa memindahkan apa pun.
fn ke_upper_in_place(kata: &mut [String]) {
    for k in kata.iter_mut() {
        k.make_ascii_uppercase();
    }
}

fn main() {
    let data = String::from("  belajar rust  ");
    println!("data awal    : {data:?}");

    // Perhatikan: `data` dipindahkan ke `bersihkan`. Setelah ini `data` tidak
    // bisa dipakai lagi; `teks` yang menjadi pemiliknya.
    let teks = bersihkan(data);
    println!("setelah trim : {teks:?}");

    // `teks` dipindahkan lagi ke `rapikan`, hasilnya dimiliki `hasil`.
    let hasil = rapikan(teks);
    println!("setelah upper: {hasil:?}");

    // Membangun Vec<String> lalu mengonsumsinya lewat `into_iter`.
    let kata = vec![String::from("a"), String::from("bb"), String::from("ccc")];
    println!("vec awal     : {kata:?}");
    let panjang = panjang_per_kata(kata);
    let total: usize = panjang.iter().sum();
    println!("panjang      : {panjang:?} (total {total})");

    // In-place mutation: pemilik tetap `kata_kedua`, hanya dipinjam sebentar.
    let mut kata_kedua = vec![String::from("a"), String::from("bb"), String::from("ccc")];
    ke_upper_in_place(&mut kata_kedua);
    println!("in-place     : {kata_kedua:?}");
}
