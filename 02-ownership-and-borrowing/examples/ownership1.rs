//! # Lesson 02.01 — Stack, heap, dan move
//!
//! **Difficulty:** Menengah · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** kepemilikan nilai, move semantics, stack vs heap
//! **Prasyarat:** seluruh fase 01
//! **Jalankan:** `cargo run --example ownership1`
//! **Hasil belajar:** kamu bisa menjelaskan kenapa `let b = a;` membuat `a`
//! tidak bisa dipakai lagi (untuk tipe heap), dan kenapa aturan ini menghapus
//! seluruh kelas bug (double free, use-after-free).
//!
//! ## Penjelasan
//!
//! **Stack** menyimpan data berukuran tetap dan sudah diketahui saat compile.
//! Alokasinya sangat cepat (hanya menggeser pointer), tetapi isinya hilang saat
//! fungsi selesai.
//!
//! **Heap** menyimpan data berukuran dinamis. Kita meminta memori lewat
//! allocator, mendapat alamat, dan harus mengembalikannya. `String` dan `Vec`
//! menyimpan buffer-nya di heap; variabelnya sendiri (pointer + panjang +
//! kapasitas) ada di stack.
//!
//! Kalau dua variabel "memiliki" buffer heap yang sama, siapa yang membebaskan?
//! C/C++ menyerahkan keputusan itu kepada programmer, dan salah memilih
//! menghasilkan double free atau memory leak. Rust memilih solusi berbeda:
//! menyalin pointer berarti **memindahkan** kepemilikan. Variabel lama menjadi
//! tidak valid, dan compiler menolak pemakaiannya.
//!
//! Inilah *move*. Untuk tipe yang seluruh datanya ada di stack dan murah disalin
//! (`i32`, `bool`, `char`, tuple dari tipe-tipe itu), Rust menyalin nilainya
//! sehingga variabel lama tetap bisa dipakai. Itu topik `ownership2`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! x = 5, y = 5 (keduanya valid: i32 itu Copy)
//! s2 = halo (s1 sudah dipindahkan)
//! panjang "halo" = 4
//! v2 = [1, 2, 3] (v1 dipindahkan, bukan disalin)
//! setelah clone: asli = halo, salinan = halo
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus komentar pada `println!("s1 = {s1}");`. Compiler memberi
//!    `error[E0382]: borrow of moved value: 's1'`. Perhatikan ia menunjukkan
//!    **tempat move terjadi** — itu informasi yang sangat berguna.
//! 2. Ganti `let s2 = s1;` menjadi `let s2 = s1.clone();`. Sekarang `s1` masih
//!    valid karena buffer heap diduplikasi. Lihat berapa biaya yang tersembunyi
//!    di balik satu kata `clone`.
//! 3. Tambahkan `let t = (1, 2.0, 'a'); let u = t;` lalu cetak keduanya. Tuple
//!    yang seluruh isinya `Copy` juga `Copy`, jadi `t` tetap valid.
//!
//! ## Latihan
//!
//! Buat fungsi `fn ambil_terakhir(mut v: Vec<i32>) -> Option<i32>` yang
//! memindahkan `Vec` ke dalam fungsi dan mengembalikan elemen terakhir, lalu
//! panggil dan buktikan `Vec` asli tidak bisa dipakai lagi. Solusi:
//! `exercises/intermediate/solutions/ex_ownership1.rs`.
//!
//! ## Kesalahan umum
//!
//! Menulis loop yang memindahkan nilai di iterasi pertama:
//!
//! ```text
//! let nama = String::from("Ana");
//! for _ in 0..2 {
//!     println!("{nama}");   // iterasi kedua: use of moved value?
//! }
//! ```
//!
//! Sebenarnya ini **berhasil** karena `println!` hanya meminjam (`&nama`).
//! Error muncul jika kamu menulis `let x = nama;` di dalam loop. Pola amannya:
//! pindahkan (move) sekali di luar loop, atau pinjam dengan `&`.

fn main() {
    // Keduanya di stack dan bertipe Copy: penyalinan nilai, bukan move.
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y} (keduanya valid: i32 itu Copy)");

    // `s1` memiliki buffer di heap. `s2 = s1` memindahkan kepemilikan.
    let s1 = String::from("halo");
    let s2 = s1;
    // Baris berikut tidak akan compile — `s1` sudah tidak memiliki nilainya.
    // println!("s1 = {s1}");
    println!("s2 = {s2} (s1 sudah dipindahkan)");

    // Karena `s2` adalah pemilik, ia bisa dipinjam berulang kali.
    println!("panjang \"{s2}\" = {}", s2.len());

    // Vec juga memiliki data di heap: assignment memindahkan.
    let v1 = vec![1, 2, 3];
    let v2 = v1;
    println!("v2 = {v2:?} (v1 dipindahkan, bukan disalin)");

    // `.clone()` membuat salinan dalam (deep copy) — data benar-benar terduplikasi.
    let asli = String::from("halo");
    let salinan = asli.clone();
    println!("setelah clone: asli = {asli}, salinan = {salinan}");

    // Setelah scope main selesai, pemilik terakhir membebaskan memori.
    // Tidak ada free() manual dan tidak ada garbage collector.
}
