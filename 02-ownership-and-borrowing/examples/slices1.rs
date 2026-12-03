//! # Lesson 02.07 — String slice (`&str`)
//!
//! **Difficulty:** Menengah · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** slice `&s[a..b]`, batas karakter, mengembalikan slice dari fungsi
//! **Prasyarat:** `borrowing3`
//! **Jalankan:** `cargo run --example slices1`
//! **Hasil belajar:** kamu bisa memotong teks tanpa menyalin, dan tahu kenapa
//! `&str` adalah tipe yang tepat untuk parameter fungsi.
//!
//! ## Penjelasan
//!
//! Slice adalah **tampilan** (view) ke sebagian data milik orang lain. Ia
//! menyimpan pointer + panjang, bukan data itu sendiri. Karena itu memotong
//! string tidak mengalokasi memori.
//!
//! Sintaks `&s[a..b]` memotong **byte** `a` sampai sebelum `b`:
//!
//! | Ekspresi | Arti |
//! | --- | --- |
//! | `&s[..5]` | 5 byte pertama |
//! | `&s[5..]` | dari byte ke-5 sampai akhir |
//! | `&s[..]` | seluruh string |
//! | `&s[2..8]` | byte 2..7 |
//!
//! Dua operasi penting:
//!
//! - `s.get(a..b)` → `Option<&str>`, aman untuk indeks yang tidak pasti.
//! - `s.split(' ')`, `s.split_once(':')`, `s.trim()` → mengembalikan slice ke
//!   dalam `s`, bukan `String` baru.
//!
//! Karena hasil slice menunjuk ke data pemilik, pemilik tidak boleh diubah atau
//! dibebaskan selama slice masih dipakai. Compiler mengatur ini lewat lifetime
//! (lesson berikutnya).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! utuh      : belajar rust itu seru
//! kata 1    : belajar (7 byte)
//! sisa      : rust itu seru
//! tanpa spasi: [belajar, rust, itu, seru]
//! key=user value=ana
//! di luar batas: None
//! huruf awal : b
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `let teks = "belajar rust itu seru";` menjadi teks berisi karakter
//!    multibyte, mis. `"é teks"`. Lalu potong `&teks[0..1]` dan jalankan.
//!    Program panic: `byte index 1 is not a char boundary`. Perbaikan:
//!    pakai `.chars()`, `char_indices()`, atau `.get()`.
//! 2. Ganti `split_once(' ')` dengan `split_whitespace().next()` dan lihat
//!    bagaimana hasilnya berbeda untuk input dengan spasi ganda.
//! 3. Buat fungsi `fn tanpa_spasi(s: &str) -> &str { s.trim() }`, nilai
//!    kembaliannya adalah slice dari input — perhatikan lifetime-nya nanti.
//!
//! ## Latihan
//!
//! Buat `fn domain(email: &str) -> Option<&str>` yang mengembalikan bagian
//! setelah `@` tanpa mengalokasi `String` baru. Solusi:
//! `exercises/intermediate/solutions/ex_borrow1.rs`.
//!
//! ## Kesalahan umum
//!
//! Mengindeks dengan `&s[i]` (satu indeks). Itu tidak menghasilkan karakter,
//! dan bahkan bukan slice. Untuk mengambil satu karakter: `s.chars().nth(i)`.
//! Untuk satu byte: `s.as_bytes()[i]` (hanya valid untuk ASCII).

/// Mengembalikan slice dari input — tidak ada alokasi.
fn kata_pertama(s: &str) -> &str {
    // `split_once` mengembalikan Option<(&str, &str)>, keduanya slice dari `s`.
    s.trim().split_once(' ').map_or(s.trim(), |(kata, _)| kata)
}

fn main() {
    let teks = "belajar rust itu seru";
    println!("utuh      : {teks}");

    let kata = kata_pertama(teks);
    println!("kata 1    : {kata} ({} byte)", kata.len());

    // Sisa string setelah kata pertama.
    let sisa = teks.split_once(' ').map(|(_, sisa)| sisa).unwrap_or("");
    println!("sisa      : {sisa}");

    // `split_whitespace` menghasilkan iterator slice-slice.
    let kata_kata: Vec<&str> = teks.split_whitespace().collect();
    println!("tanpa spasi: {kata_kata:?}");

    // Memotong pasangan key=value tanpa membuat String baru.
    let pasangan = "user=ana";
    if let Some((k, v)) = pasangan.split_once('=') {
        println!("key={k} value={v}");
    }

    // `get` mengembalikan Option, aman terhadap batas yang salah.
    println!("di luar batas: {:?}", teks.get(0..100));

    // Satu karakter pertama lewat iterator char.
    println!("huruf awal : {}", teks.chars().next().unwrap_or('-'));
}
