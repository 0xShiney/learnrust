//! # Lesson 02.05 — Referensi mutable dan aturan eksklusif
//!
//! **Difficulty:** Menengah · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** `&mut T`, aturan XOR (satu penulis atau banyak pembaca)
//! **Prasyarat:** `borrowing1`
//! **Jalankan:** `cargo run --example borrowing2`
//! **Hasil belajar:** kamu bisa mengubah data lewat referensi, dan tahu persis
//! kenapa compiler menolak kombinasi `&` + `&mut` pada waktu yang sama.
//!
//! ## Penjelasan
//!
//! Untuk mengubah melalui referensi, dua hal harus benar:
//!
//! 1. Variabel pemiliknya `mut`: `let mut data = ...;`
//! 2. Referensinya mutable: `&mut data`.
//!
//! Aturan eksklusif:
//!
//! ```text
//! banyak &T     -> boleh (read-only, tidak ada perubahan)
//! satu &mut T   -> boleh (hanya satu penulis, tidak ada pembaca)
//! &T + &mut T   -> TIDAK boleh pada saat bersamaan
//! ```
//!
//! "Pada saat bersamaan" penting. Compiler menganalisis **masa hidup efektif**
//! referensi (non-lexical lifetimes): ia berakhir pada pemakaian terakhir.
//! Jadi ini legal:
//!
//! ```text
//! let r = &data;
//! println!("{r}");   // pemakaian terakhir r
//! data.push('!');    // aman: r sudah tidak dipakai
//! ```
//!
//! Aturan ini mencegah data race **pada compile-time**, itulah sebabnya Rust
//! menyebut dirinya "fearless concurrency".
//!
//! ## Output yang diharapkan
//!
//! ```text
//! sebelum diubah (lewat &): halo
//! setelah tambah eksklamasi: halo!
//! setelah ubah huruf        : Halo!
//! total setelah tambah      : [10, 20, 30, 40]
//! {}
//! ```
//!
//! ## Eksperimen
//!
//! 1. Pindahkan `let r = &teks;` ke **atas** `tambah_eksklamasi(&mut teks)` dan
//!    gunakan `r` setelahnya. Kamu akan mendapat `E0502: cannot borrow 'teks'
//!    as mutable because it is also borrowed as immutable`.
//! 2. Dalam `ganti_huruf`, hapus `*`. Compiler menjelaskan bahwa
//!    `String::replace_range` butuh `&mut self` tetapi kamu punya `&mut &mut String`.
//! 3. Buat dua `&mut` sekaligus:
//!    `let a = &mut v; let b = &mut v;` → `E0499: cannot borrow 'v' as mutable
//!    more than once at a time`.
//!
//! ## Latihan
//!
//! Buat `fn tambah_semua(v: &mut Vec<i32>, nilai: i32)` yang menambahkan `nilai`
//! ke setiap elemen. Panggil tiga kali berturut-turut pada `Vec` yang sama, lalu
//! cetak hasilnya — tanpa satu pun `clone()`.
//!
//! ## Kesalahan umum
//!
//! Menyimpan referensi mutable di dalam `struct` lalu mecoba memakainya
//! bersamaan dengan referensi lain. Solusinya biasanya bukan `unsafe`, tapi
//! mempersempit scope (blok `{}`), memindahkan data ke dalam struct, atau
//! memakai `RefCell`/`Mutex` (fase 09) bila memang perlu interior mutability.

/// `s: &mut String` — boleh mengubah isi `String` milik pemanggil.
fn tambah_eksklamasi(s: &mut String) {
    s.push('!');
}

/// Deref eksplisit `*s` memberi `String`; `replace_range` mengubah di tempat.
fn ganti_huruf(s: &mut String) {
    if !s.is_empty() {
        // `..1` adalah range byte 0..1. Aman di sini karena huruf ASCII = 1 byte.
        s.replace_range(..1, "H");
    }
}

/// Meminjam `Vec` secara mutable, menambah elemen tanpa memindahkannya.
fn tambah_elemen(v: &mut Vec<i32>, nilai: i32) {
    v.push(nilai);
}

fn main() {
    let mut teks = String::from("halo");

    // Borrow immutable, dipakai, lalu selesai (NLL).
    {
        let r = &teks;
        println!("sebelum diubah (lewat &): {r}");
    }

    // Sekarang boleh borrow mutable karena tidak ada pembaca aktif.
    tambah_eksklamasi(&mut teks);
    println!("setelah tambah eksklamasi: {teks}");

    ganti_huruf(&mut teks);
    println!("setelah ubah huruf        : {teks}");

    let mut angka = vec![10, 20, 30];
    tambah_elemen(&mut angka, 40);
    println!("total setelah tambah      : {angka:?}");

    // Pola idiomatik: `&mut` hanya selama satu statement.
    for n in &mut angka {
        *n += 0; // deref untuk mengubah nilai di balik referensi
    }

    // Beberapa pinjaman berurutan pada variabel yang sama: sah, karena tiap
    // pinjaman selesai sebelum yang berikutnya dimulai.
    let mut kurung = String::new();
    tambah_char(&mut kurung, '{');
    tambah_char(&mut kurung, '}');
    println!("{kurung}");
}

/// Helper kecil untuk contoh terakhir.
fn tambah_char(s: &mut String, c: char) {
    s.push(c);
}
