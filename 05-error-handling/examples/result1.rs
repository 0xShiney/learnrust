//! # Lesson 05.01 — `Result<T, E>`
//!
//! **Difficulty:** Menengah · **Fase:** 05-error-handling
//! **Konsep:** `Result`, `Ok`/`Err`, `match`, `map_err`, `unwrap_or_else`
//! **Prasyarat:** fase 04 (`option1`)
//! **Jalankan:** `cargo run --example result1`
//! **Hasil belajar:** kamu bisa memakai `Result` alih-alih panic, dan memilih
//! combinator yang tepat untuk merangkai operasi yang bisa gagal.
//!
//! ## Penjelasan
//!
//! ```text
//! enum Result<T, E> { Ok(T), Err(E) }
//! ```
//!
//! `Result` memaksa pemanggil menghadapi kegagalan. Tidak ada "exception yang
//! tidak terlihat" — kalau sebuah fungsi bisa gagal, tipenya menyatakan itu.
//!
//! Combinator penting:
//!
//! | Method | Fungsi |
//! | --- | --- |
//! | `map(f)` | ubah nilai `Ok`, `Err` tetap |
//! | `map_err(f)` | ubah tipe error |
//! | `and_then(f)` | lanjutkan operasi yang juga bisa gagal |
//! | `unwrap_or(v)` | nilai default untuk `Err` |
//! | `unwrap_or_else(f)` | default dihitung dari error |
//! | `is_ok()` / `is_err()` | cek tanpa membongkar |
//! | `ok()` / `err()` | ubah menjadi `Option` |
//!
//! `Result` juga bisa dikonversi menjadi `Option` dan sebaliknya
//! (`Option::ok_or`). Gunakan `Result` bila **penyebab** kegagalan penting,
//! `Option` bila tidak.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! parse "42"  : Ok(42)
//! parse "x"   : Err("bukan angka: x")
//! map         : Ok(84)
//! and_then    : Ok(21)
//! default     : 0
//! is_err?     : true
//! umur        : bukan angka: x
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `map_err` pada `parse_umur` menjadi `map` — tipe hasilnya berubah dan
//!    `fmt::Display` tidak lagi berlaku untuk `ParseIntError` (hanya `Debug`).
//! 2. Tambahkan `.filter(|v| *v <= 150)` pada `parse_umur`: `Result` punya
//!    `filter`, tapi butuh error yang sama untuk kasus gagal — coba dan baca
//!    pesan compiler-nya.
//! 3. Bandingkan `parse("42").unwrap_or(0)` dan `parse("42").unwrap_or_else(|_| 0)`.
//!    Perbedaannya: closure hanya dijalankan saat `Err`.
//!
//! ## Latihan
//!
//! Buat `fn rata_rata(v: &[i32]) -> Result<f64, String>` yang mengembalikan
//! error berpesan jelas bila slice kosong, lalu cetak hasil untuk kasus sukses
//! dan gagal.
//!
//! ## Kesalahan umum
//!
//! Membiasakan `.unwrap()` pada hasil yang berasal dari input pengguna. Contoh:
//! `let umur: u32 = input.trim().parse().unwrap();` — satu baris input salah
//! membuat program crash. Selalu tangani `Err` untuk data eksternal.

/// Mengubah teks menjadi angka, dengan pesan error yang ramah.
fn parse(s: &str) -> Result<i32, String> {
    s.trim()
        .parse::<i32>()
        // map_err mengubah ParseIntError menjadi String yang siap ditampilkan.
        .map_err(|_| format!("bukan angka: {s}"))
}

/// Validasi tambahan: umur harus 0..=150.
fn parse_umur(s: &str) -> Result<i32, String> {
    let n = parse(s)?;
    if !(0..=150).contains(&n) {
        return Err(format!("umur tidak masuk akal: {n}"));
    }
    Ok(n)
}

fn main() {
    println!("parse \"42\"  : {:?}", parse("42"));
    println!("parse \"x\"   : {:?}", parse("x"));

    // map: mengubah nilai sukses, error dilewatkan.
    println!("map         : {:?}", parse("42").map(|n| n * 2));

    // and_then: rangkaian operasi yang bisa gagal (butuh fungsi -> Result).
    let setengah = |n: i32| -> Result<i32, String> {
        if n % 2 == 0 {
            Ok(n / 2)
        } else {
            Err(String::from("ganjil"))
        }
    };
    println!("and_then    : {:?}", parse("42").and_then(setengah));

    println!("default     : {}", parse("x").unwrap_or(0));
    println!("is_err?     : {}", parse("x").is_err());

    // Menangani kedua kemungkinan secara eksplisit.
    match parse_umur("x") {
        Ok(n) => println!("umur        : {n}"),
        Err(pesan) => println!("umur        : {pesan}"),
    }
}
