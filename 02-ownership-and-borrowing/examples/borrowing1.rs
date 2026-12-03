//! # Lesson 02.04 — Referensi immutable (`&T`)
//!
//! **Difficulty:** Menengah · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** borrowing, `&T`, deref, banyak peminjam sekaligus
//! **Prasyarat:** `ownership3`
//! **Jalankan:** `cargo run --example borrowing1`
//! **Hasil belajar:** kamu bisa meminjamkan data tanpa kehilangan
//! kepemilikannya, dan paham kenapa banyak `&T` boleh hidup bersamaan.
//!
//! ## Penjelasan
//!
//! **Borrowing** = meminjamkan nilai tanpa memindahkan kepemilikan. Ditulis
//! dengan `&` di depan tipe: `&String`, `&Vec<i32>`, `&str`, `&[i32]`.
//!
//! Aturan (akan muncul lagi di `borrowing2`):
//!
//! > Pada satu waktu, kamu boleh punya **banyak referensi immutable** (`&T`)
//! > **atau** **satu referensi mutable** (`&mut T`), tidak keduanya.
//!
//! Alasannya: banyak pembaca aman karena tidak ada yang mengubah data; satu
//! penulis aman karena tidak ada pembaca yang melihat keadaan setengah jadi.
//! Compiler menegakkan ini saat compile-time, tanpa lock dan tanpa runtime check.
//!
//! Referensi adalah nilai kecil (satu pointer). Mengirim `&data` jauh lebih murah
//! daripada `data.clone()`. Untuk data besar, perbedaannya signifikan.
//!
//! Deref terjadi otomatis pada method call: `r.len()` sama dengan `(*r).len()`,
//! tapi untuk `println!` dan assignment kamu kadang perlu `*` eksplisit.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! pemilik masih valid: belajar rust
//! lewat referensi     : 12 byte
//! dua pembaca         : 12 dan 12
//! nilai hasil deref   : 42
//! slice pinjaman      : [1, 2, 3]
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `fn hitung_byte(s: &String)` menjadi `fn hitung_byte(s: String)`.
//!    Pemanggilan `hitung_byte(&teks)` kemudian error `E0308`. Sebaliknya,
//!    panggil dengan `hitung_byte(teks.clone())` bila memang ingin memindahkan
//!    salinan — perhatikan biayanya.
//! 2. Tambahkan `let lain = &teks;` lalu `let lagi = &teks;`. Tiga referensi
//!    immutable sekaligus tetap legal.
//! 3. Coba `*r = 100;` pada referensi immutable. Error
//!    `E0594: cannot assign to '*r', which is behind a '&' reference`.
//!
//! ## Latihan
//!
//! Tulis `fn rata_rata(nilai: &[f64]) -> Option<f64>` yang mengembalikan `None`
//! untuk slice kosong. Panggil dengan array dan dengan `Vec` yang dipinjam, dan
//! pastikan data aslinya tidak berubah.
//!
//! ## Kesalahan umum
//!
//! Menulis `let r = &teks;` lalu mencoba memindahkan isinya:
//! `let s = *r;` untuk `String`. Error `E0507: cannot move out of a shared
//! reference`. Referensi immutable tidak memberi izin memindahkan data — itu
//! inti dari "shared". Gunakan `.to_string()`/`.clone()` bila benar-benar perlu
//! memiliki salinan.

/// Menerima `&String`: hanya melihat, tidak mengambil alih.
///
/// Ini **contoh yang sengaja kurang baik**: `&str` lebih umum dan menerima
/// `String` maupun literal. Clippy memperingatkan hal yang sama.
#[allow(clippy::ptr_arg)]
fn hitung_byte(s: &String) -> usize {
    // Method call otomatis melakukan deref: s.len() == (*s).len()
    s.len()
}

fn main() {
    let teks = String::from("belajar rust");

    // `&teks` membuat referensi; `teks` tetap pemilik.
    let r = &teks;
    println!("pemilik masih valid: {teks}");
    println!("lewat referensi     : {} byte", hitung_byte(r));

    // Dua (atau lebih) pembaca sekaligus: sah.
    let r1 = &teks;
    let r2 = &teks;
    println!("dua pembaca         : {} dan {}", r1.len(), r2.len());

    // `*` (deref) mengambil nilai di balik referensi. Untuk tipe Copy hasilnya
    // salinan nilai; variabel aslinya tetap valid.
    let angka = 42;
    let pinjam = &angka;
    let disalin = *pinjam;
    println!("nilai hasil deref   : {disalin}");

    // Slice `&[i32]` juga referensi: meminjam sebagian/seluruh Vec.
    let v = [1, 2, 3];
    let potongan: &[i32] = &v[..];
    println!("slice pinjaman      : {potongan:?}");
}
