//! # Lesson 01.10 — Input, output, dan `parse`
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** `std::io::stdin`, `read_line`, `trim`, `parse`, menangani input salah
//! **Prasyarat:** `loops1`
//! **Jalankan (interaktif):** `cargo run --example io1`
//! **Jalankan (non-interaktif):** `echo "12 30" | cargo run --example io1`
//! **Hasil belajar:** kamu bisa membaca input pengguna dengan aman tanpa panic
//! ketika input tidak valid.
//!
//! ## Penjelasan
//!
//! Membaca input di Rust memerlukan tiga langkah:
//!
//! 1. Siapkan `String` kosong yang bisa diubah (`let mut baris = String::new()`).
//! 2. Panggil `stdin().read_line(&mut baris)` — fungsi ini **menambahkan** ke
//!    string, tidak menimpanya, dan mengembalikan `Result<usize, io::Error>`.
//! 3. Bersihkan newline dengan `.trim()`, lalu ubah ke tipe lain dengan
//!    `.parse::<T>()` yang mengembalikan `Result<T, ParseError>`.
//!
//! Perhatikan: `read_line` mengembalikan `Result`, jadi kita harus memutuskan
//! apa yang terjadi ketika I/O gagal. Di sini kita pakai `expect` dengan pesan
//! jelas karena kegagalan stdin pada program interaktif praktis tidak bisa
//! dipulihkan. Fase 05 membahas `?` untuk meneruskan error.
//!
//! `parse` **tidak** pernah panic; ia mengembalikan `Result` sehingga kita bisa
//! menampilkan pesan ramah.
//!
//! ## Output yang diharapkan
//!
//! Untuk input `12 30`:
//!
//! ```text
//! Masukkan dua angka dipisah spasi:
//! jumlah 12 + 30 = 42
//! ```
//!
//! Untuk input yang salah (`a b`):
//!
//! ```text
//! Masukkan dua angka dipisah spasi:
//! input tidak valid: 'a' bukan angka
//! ```
//!
//! Bagian "Masukkan dua angka" selalu sama; isi hasil bergantung pada input.
//!
//! ## Eksperimen
//!
//! 1. Jalankan tanpa input (`cargo run --example io1` lalu tekan `Ctrl+D`).
//!    `read_line` mengembalikan `Ok(0)`, `baris` kosong, dan program mencetak
//!    pesan "input kosong". Tangani kasus ini secara eksplisit.
//! 2. Ubah `parse::<i64>()` menjadi `parse::<u8>()` lalu masukkan `300`.
//!    Error-nya bukan panic, tapi `ParseIntError` dengan pesan
//!    "number too large to fit in target type".
//! 3. Ganti `read_line` dengan `read_to_string` dan kirim input lewat pipe.
//!    `read_to_string` membaca **seluruh** stdin sampai EOF, bukan satu baris.
//!
//! ## Latihan
//!
//! Ubah program agar mengulang terus sampai pengguna memasukkan `exit`, dan
//! menjaga total semua angka yang valid. Gunakan kombinasi `loop`, `match` pada
//! hasil `parse`, dan `break`.
//!
//! ## Kesalahan umum
//!
//! Lupa `trim()`: `"12\n".parse::<i64>()` gagal karena newline bukan digit.
//! Gejalanya sering membingungkan — input terlihat benar di layar tapi parse
//! error. Selalu `.trim()` hasil `read_line`.
//!
//! Kesalahan kedua: menulis `read_line(baris)` tanpa `&mut`. Compiler
//! menyarankan `&mut baris` karena `read_line` membutuhkan referensi mutable
//! (fase 02 menjelaskan alasannya).

use std::io::{self, Write};

fn main() {
    print!("Masukkan dua angka dipisah spasi:\n> ");
    // stdout di-buffer; `flush` memaksa prompt tampil sebelum menunggu input.
    io::stdout().flush().expect("gagal flush stdout");

    let mut baris = String::new();
    // `expect` di sini untuk error I/O, bukan untuk input yang salah.
    let dibaca = io::stdin()
        .read_line(&mut baris)
        .expect("gagal membaca stdin");

    if dibaca == 0 || baris.trim().is_empty() {
        println!("input kosong");
        return;
    }

    // `split_whitespace` menghasilkan iterator potongan tanpa spasi/newline.
    let mut bagian = baris.split_whitespace();

    let kiri = bagian.next().unwrap_or("");
    let kanan = bagian.next().unwrap_or("");

    // `match` pada Result: dua kemungkinan, dua lengan, tanpa `unwrap`.
    match (kiri.parse::<i64>(), kanan.parse::<i64>()) {
        (Ok(a), Ok(b)) => println!("jumlah {a} + {b} = {}", a + b),
        (Err(_), _) => println!("input tidak valid: '{kiri}' bukan angka"),
        (_, Err(_)) => println!("input tidak valid: '{kanan}' bukan angka"),
    }
}
