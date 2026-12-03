//! # Lesson 01.09 — `loop`, `while`, dan `for`
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** tiga bentuk loop, `break` dengan nilai, label loop, range
//! **Prasyarat:** `control_flow1`
//! **Jalankan:** `cargo run --example loops1`
//! **Hasil belajar:** kamu bisa memilih loop yang tepat, menghentikan loop
//! bersarang dengan label, dan memakai `loop` sebagai expression.
//!
//! ## Penjelasan
//!
//! - `loop { }` — berulang tanpa henti sampai `break`. Karena itu ia boleh
//!   menghasilkan nilai: `let x = loop { break 42; };`.
//! - `while kondisi { }` — berhenti saat kondisi `false`.
//! - `for pola in iterator { }` — bentuk yang paling sering dipakai, aman
//!   terhadap kesalahan indeks, dan paling idiomatik di Rust.
//!
//! `for` di Rust bekerja pada **iterator**, bukan indeks. `0..5` adalah range
//! `0,1,2,3,4`; `0..=5` inklusif sampai 5; `.rev()` membalik; `.enumerate()`
//! memberi `(index, value)`.
//!
//! Loop punya label `'nama:` untuk `break`/`continue` pada loop luar dari dalam
//! loop bersarang.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! loop dengan break nilai: 15
//! while: 3 2 1
//! for range: 0 1 2 3 4
//! enumerate: 0=apel 1=mangga 2=jeruk
//! label: (0, 3) pertama kali jumlah >= 3
//! continue skip bilangan genap: 1 3
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `for i in 0..data.len()` pada bagian `enumerate` menjadi
//!    `for (i, buah) in data.iter().enumerate()` lalu hapus indexing. Rasakan
//!    bedanya: tidak ada lagi kemungkinan `index out of bounds`.
//! 2. Hapus `'outer:` pada label. Compiler memberi
//!    `error[E0426]: use of undeclared label 'outer'`.
//! 3. Ubah `while n > 0` menjadi `while n != 0` dan biarkan `n` melewati nol.
//!    Loop tidak berhenti (karena `n` negatif dan `n -= 1` makin kecil) — hentikan
//!    dengan `Ctrl+C`. Ini contoh bug logika yang tidak dicegah compiler.
//!
//! ## Latihan
//!
//! Cetak tabel perkalian 1..=5 dalam bentuk grid memakai `for` bersarang, dengan
//! format lebar tetap (`{:>3}`) supaya kolom rata. Kemudian hentikan pencetakan
//! baris 4 memakai `break` berlabel.
//!
//! ## Kesalahan umum
//!
//! Memakai `i <= vec.len()` pada loop berbasis indeks. Untuk `Vec` berisi 3
//! elemen, indeks valid hanya `0..=2`, sehingga `i == 3` panic dengan
//! `index out of bounds`. Perbaikannya: `i < vec.len()`, atau lebih baik lagi
//! pakai `for item in &vec`.

fn main() {
    // `loop` + `break nilai` = expression yang bisa di-assign.
    let mut total = 0;
    let mut n = 1;
    let hasil = loop {
        total += n;
        if n == 5 {
            break total; // keluar dari loop dan menghasilkan total
        }
        n += 1;
    };
    println!("loop dengan break nilai: {hasil}");

    // `while`: kondisi dievaluasi sebelum setiap iterasi.
    let mut hitung = 3;
    print!("while:");
    while hitung > 0 {
        print!(" {hitung}");
        hitung -= 1;
    }
    println!();

    // `for` atas range eksklusif 0..5.
    print!("for range:");
    for i in 0..5 {
        print!(" {i}");
    }
    println!();

    // `.iter().enumerate()` memberi indeks dan referensi elemen.
    let data = ["apel", "mangga", "jeruk"];
    print!("enumerate:");
    for (i, buah) in data.iter().enumerate() {
        print!(" {i}={buah}");
    }
    println!();

    // Loop bersarang dengan label: `break 'outer` keluar dari keduanya.
    let mut ditemukan = (0, 0);
    'outer: for baris in 0..5 {
        for kolom in 0..5 {
            if baris + kolom >= 3 {
                ditemukan = (baris, kolom);
                break 'outer;
            }
        }
    }
    println!(
        "label: ({}, {}) pertama kali jumlah >= 3",
        ditemukan.0, ditemukan.1
    );

    // `continue` melewati iterasi saat ini.
    print!("continue skip bilangan genap:");
    for i in 1..5 {
        if i % 2 == 0 {
            continue;
        }
        print!(" {i}");
    }
    println!();
}
