//! # Lesson 01.05 — Tuple dan array
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** tuple, array berukuran tetap, destructuring, indexing
//! **Prasyarat:** `types1`
//! **Jalankan:** `cargo run --example types2`
//! **Hasil belajar:** kamu bisa menyimpan beberapa nilai sekaligus dan tahu
//! kapan memakai tuple (tipe boleh beda) versus array (tipe sama, panjang tetap).
//!
//! ## Penjelasan
//!
//! **Tuple** mengelompokkan nilai dengan tipe yang boleh berbeda, panjangnya
//! tetap, dan diakses dengan `.0`, `.1`, dst. Tuple berguna untuk mengembalikan
//! beberapa nilai dari satu fungsi.
//!
//! **Array** berisi elemen bertipe sama dengan panjang yang ditentukan di tipe:
//! `[i32; 3]`. Panjangnya bagian dari tipe, sehingga `[i32; 3]` dan `[i32; 4]`
//! adalah tipe berbeda. Array disimpan di stack (bila isinya kecil dan `Copy`).
//!
//! Indeks array dimulai dari 0. Mengakses di luar batas **panic** saat runtime
//! (`index out of bounds`), bukan undefined behavior — ini jaminan keamanan Rust.
//! Kalau butuh ukuran yang berubah-ubah, gunakan `Vec<T>` (fase 03).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! titik        : (3, -1)
//! x=3 y=-1
//! koordinat[2]: 5
//! jumlah       : 15
//! rata-rata    : 3.00
//! di luar batas: None
//! ```
//!
//! ## Eksperimen
//!
//! 1. Akses `koordinat[5]`. Program panic dengan pesan
//!    `index out of bounds: the len is 5 but the index is 5`. Perhatikan bahwa
//!    ini terjadi saat **runtime**, bukan compile-time, karena indeks bisa
//!    berasal dari input pengguna.
//! 2. Ganti `let koordinat = [1, 2, 3, 4, 5];` menjadi `[0; 5]` — semua elemen
//!    menjadi 0. Sintaks `[nilai; jumlah]` adalah cara menginisialisasi array
//!    dengan nilai berulang.
//! 3. Tambahkan elemen ke tuple sampai 12 elemen, lalu akses `.11`. Tuple
//!    sepanjang apa pun boleh, tapi lebih dari 3-4 elemen biasanya lebih jelas
//!    sebagai `struct` (fase 04).
//!
//! ## Latihan
//!
//! Buat fungsi `min_max(&[i32; 5]) -> (i32, i32)` yang mengembalikan nilai
//! terkecil dan terbesar sebagai tuple, lalu cetak hasilnya. Solusi:
//! `exercises/beginner/solutions/ex_basics2.rs`.
//!
//! ## Kesalahan umum
//!
//! Mencampur tipe di dalam array: `[1, "dua", 3]` menghasilkan
//! `error[E0308]: mismatched types`. Array menuntut satu tipe untuk semua
//! elemen. Gunakan tuple (jika jumlah elemennya tetap dan sedikit) atau enum
//! (fase 04) untuk data heterogen.

fn main() {
    // Tuple: tipe elemen boleh berbeda, panjang tetap.
    let titik = (3, -1);
    println!("titik        : {titik:?}");

    // Destructuring: memecah tuple menjadi variabel baru.
    let (x, y) = titik;
    println!("x={x} y={y}");
    // Akses langsung juga bisa: titik.0, titik.1

    // Array: 5 elemen i32, panjang bagian dari tipe.
    let koordinat = [1, 2, 3, 4, 5];
    println!("koordinat[2]: {}", koordinat[2]);

    // Menghitung total dengan loop for (detail loop ada di lesson loops1).
    let mut jumlah = 0;
    for nilai in koordinat {
        jumlah += nilai;
    }
    println!("jumlah       : {jumlah}");
    // Panjang array diketahui compile-time; .len() tetap berguna.
    let rata_rata = jumlah as f64 / koordinat.len() as f64;
    println!("rata-rata    : {rata_rata:.2}");

    // Akses aman: `.get()` mengembalikan Option, tidak panic.
    println!("di luar batas: {:?}", koordinat.get(99));
}
