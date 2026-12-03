//! # Lesson 02.02 — `Copy`, `Clone`, dan ownership pada parameter fungsi
//!
//! **Difficulty:** Menengah · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** trait `Copy`, trait `Clone`, passing by value, borrow sebagai alternatif
//! **Prasyarat:** `ownership1`
//! **Jalankan:** `cargo run --example ownership2`
//! **Hasil belajar:** kamu bisa memutuskan kapan butuh `.clone()`, kapan cukup
//! pinjam, dan tahu tipe mana yang otomatis `Copy`.
//!
//! ## Penjelasan
//!
//! `Copy` adalah trait penanda: tipe yang mengimplementasikannya disalin
//! **implicit** saat dipakai, sehingga variabel lama tetap valid. Yang `Copy`:
//! semua tipe angka, `bool`, `char`, reference (`&T`), dan composite (tuple,
//! array) yang seluruh isinya `Copy`.
//!
//! `String`, `Vec<T>`, `Box<T>` **tidak** `Copy` karena menyalinnya berarti
//! menduplikasi data heap. Mereka punya `Clone` (eksplisit dan bisa mahal).
//!
//! Saat memanggil fungsi, argumen dipindahkan (move) kecuali tipe tersebut
//! `Copy` atau kita mengirim referensi. Konsekuensinya penting:
//!
//! ```text
//! fn hitung_panjang(s: String) -> usize   // memakan ownership -> pemanggil kehilangan s
//! fn hitung_panjang(s: &str) -> usize     // meminjam -> pemanggil tetap punya s
//! ```
//!
//! Aturan praktis: **pinjam dulu**. Clone hanya kalau data memang perlu dua
//! salinan yang independen, atau ketika borrow checker memaksa dan ukurannya
//! kecil. Jangan jadikan `clone()` refleks untuk "mematikan error".
//!
//! ## Output yang diharapkan
//!
//! ```text
//! n setelah lulus ke fungsi: 7 (hasil gandakan = 14)
//! teks masih milik main: halo dunia
//! jumlah kata = 2
//! panjang setelah pinjam: 10
//! hasil konsumsi: HALO DUNIA
//! total = 60, daftar masih utuh: [10, 20, 30]
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah parameter `konsumsi` menjadi `s: &String`. Fungsi tetap bisa
//!    memanggil `.to_uppercase()`, dan `teks` tetap dimiliki `main` tanpa clone.
//!    Ini contoh "borrow instead of clone".
//! 2. Tambahkan `#[derive(Clone, Copy)]` pada struct kecil buatanmu dan buktikan
//!    nilainya tersalin otomatis. Lalu hapus `Copy` (sisakan `Clone`) dan lihat
//!    compiler memaksa `.clone()`.
//! 3. Panggil `konsumsi(teks)` dua kali berturut-turut dan baca error
//!    `E0382` pada pemanggilan kedua.
//!
//! ## Latihan
//!
//! Tulis dua versi fungsi yang menjumlahkan isi `Vec<i32>`: satu menerima
//! `Vec<i32>` (mengonsumsi), satu menerima `&[i32]` (meminjam). Panggil
//! keduanya pada data yang sama dan jelaskan di komentar versi mana yang bisa
//! dipakai dua kali.
//!
//! ## Kesalahan umum
//!
//! Menambahkan `.clone()` di mana-mana sampai kode penuh salinan tak perlu.
//! Itu menyembunyikan masalah desain dan bisa jadi lambat. Tanda kamu perlu
//! berpikir ulang: ketika satu nilai di-`clone()` lebih dari sekali dalam satu
//! fungsi, atau ketika data besar (mis. `Vec` berisi ribuan elemen) disalin di
//! dalam loop.

/// `i32` adalah `Copy`, sehingga pemanggil tidak kehilangan nilainya.
fn gandakan(n: i32) -> i32 {
    n * 2
}

/// Parameter `&str`: hanya meminjam teks, pemanggil tetap memiliki `String`.
fn hitung_kata(s: &str) -> usize {
    s.split_whitespace().count()
}

/// Parameter `String`: mengambil alih kepemilikan. Pemanggil tidak bisa
/// memakai variabel aslinya lagi kecuali ia melakukan `.clone()` lebih dulu.
fn konsumsi(s: String) -> String {
    s.to_uppercase()
}

fn main() {
    // Copy: `n` masih valid setelah dipakai sebagai argumen.
    let n = 7;
    let hasil = gandakan(n);
    println!("n setelah lulus ke fungsi: {n} (hasil gandakan = {hasil})");

    // Borrow: tidak ada data yang dipindahkan maupun diduplikasi.
    let teks = String::from("halo dunia");
    println!("teks masih milik main: {teks}");
    println!("jumlah kata = {}", hitung_kata(&teks));
    println!("panjang setelah pinjam: {}", teks.len());

    // Move: `teks` berpindah ke `konsumsi`. Setelah baris ini `teks` tidak valid
    // (baris berikutnya sengaja dibuat sebagai komentar).
    let besar = konsumsi(teks);
    // println!("{teks}"); // error[E0382]: borrow of moved value
    println!("hasil konsumsi: {besar}");

    // Vec dipinjam sebagai slice `&[i32]`; data asli tetap utuh.
    let daftar = vec![10, 20, 30];
    let total: i32 = daftar.iter().sum();
    println!("total = {total}, daftar masih utuh: {daftar:?}");
}
