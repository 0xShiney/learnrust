//! # Lesson 04.04 — `Option<T>`
//!
//! **Difficulty:** Menengah · **Fase:** 04-structs-enums-and-pattern-matching
//! **Konsep:** `Option`, `map`, `and_then`, `unwrap_or`, `?` pada Option
//! **Prasyarat:** `enums1`
//! **Jalankan:** `cargo run --example option1`
//! **Hasil belajar:** kamu bisa menangani "mungkin tidak ada nilai" tanpa
//! `null` dan tanpa `unwrap` yang berbahaya.
//!
//! ## Penjelasan
//!
//! Rust tidak punya `null`. Ketidakadaan nilai dinyatakan dengan enum:
//!
//! ```text
//! enum Option<T> { Some(T), None }
//! ```
//!
//! Keuntungannya: tipe `Option<T>` dan `T` adalah tipe berbeda, sehingga compiler
//! memaksa kamu memeriksa kemungkinan `None` sebelum memakai nilainya.
//!
//! Method penting:
//!
//! | Method | Fungsi |
//! | --- | --- |
//! | `map(f)` | ubah nilai di dalam `Some`, `None` tetap `None` |
//! | `and_then(f)` | seperti `map`, tapi `f` mengembalikan `Option` (hindari `Some(Some(x))`) |
//! | `unwrap_or(x)` | nilai default bila `None` |
//! | `unwrap_or_else(f)` | default dihitung hanya bila perlu |
//! | `ok_or(e)` | ubah menjadi `Result` |
//! | `is_some_and(f)` | cek kondisi pada nilai |
//!
//! `unwrap()` hanya boleh dipakai kalau kamu **tahu** nilainya `Some` dan
//! kegagalan berarti bug (mis. setelah `is_some()`). Di kode produksi, pakai
//! `?`, `unwrap_or`, atau `match`.
//!
//! Operator `?` juga bekerja pada `Option` di dalam fungsi yang mengembalikan
//! `Option`: `None` akan langsung dikembalikan.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! nilai      : Some(42)
//! map        : Some(84)
//! and_then   : Some("42")
//! default    : 0
//! map None   : None
//! rantai     : Some(7)
//! rantai 2   : None
//! hasil ?    : Some("kata kata kata")
//! positif?   : true
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `unwrap_or(0)` pada `kosong` menjadi `unwrap()`. Program panic —
//!    baca pesannya: `called 'Option::unwrap()' on a 'None' value`.
//! 2. Tambahkan `let angka: Option<i32> = Some(9); angka.map(|x| x * 2).filter(|x| *x > 100);`
//!    dan pikirkan kenapa hasilnya `None` (petunjuk: `Option` juga punya `filter`).
//! 3. Ubah `pembagi` agar mengembalikan `Result` dan bandingkan kodenya.
//!
//! ## Latihan
//!
//! Buat fungsi `fn inisial(nama_lengkap: Option<&str>) -> Option<String>` yang
//! mengembalikan huruf pertama dari dua kata pertama, atau `None` bila input
//! kosong/tidak ada. Kerjakan dengan satu rantai `map`/`and_then`.
//!
//! ## Kesalahan umum
//!
//! Menulis `option.unwrap()` untuk "menghilangkan" `Option`. Itu memindahkan
//! kegagalan dari compile-time ke runtime. Kalau nilai wajib ada, ubah tipe
//! fungsinya (`T`, bukan `Option<T>`) dan tangani kasus kosong di pemanggil.

/// Mengubah string menjadi angka; `None` bila gagal.
fn parse_opsional(s: &str) -> Option<i32> {
    s.parse().ok()
}

/// Operator `?` pada Option: None langsung dikembalikan.
fn jumlah_kata_dari_angka(s: &str) -> Option<String> {
    let n = parse_opsional(s)?; // None -> return None dari fungsi ini
    let kata = "kata ".repeat(n as usize);
    Some(kata.trim().to_string())
}

/// Mewakili pembacaan konfigurasi yang mungkin tidak ada.
fn konfigurasi(kunci: &str) -> Option<i32> {
    match kunci {
        "retry" => Some(3),
        _ => None,
    }
}

fn main() {
    let ada: Option<i32> = Some(42);
    let kosong: Option<i32> = None;

    println!("nilai      : {ada:?}");
    println!("map        : {:?}", ada.map(|x| x * 2));
    println!("and_then   : {:?}", ada.map(|x| x.to_string()));
    println!("default    : {}", konfigurasi("timeout").unwrap_or(0));
    println!("map None   : {:?}", kosong.map(|x| x * 2));

    // Rantai: parse -> cek positif -> tambah 1.
    // Ini "rantai" tiga langkah tanpa satu pun unwrap.
    let rantai = |s: &str| -> Option<i32> { parse_opsional(s).filter(|x| *x > 0).map(|x| x + 1) };
    println!("rantai     : {:?}", rantai("6"));
    println!("rantai 2   : {:?}", rantai("x"));

    // Operator `?` di dalam fungsi: input "3" -> "kata kata kata".
    println!("hasil ?    : {:?}", jumlah_kata_dari_angka("3"));

    // `is_some_and`: cek isi tanpa membongkar.
    println!("positif?   : {}", ada.is_some_and(|x| x > 0));
}
