//! # Lesson 11.12 — `tokio::fs` dan I/O file async
//!
//! **Difficulty:** Menengah · **Fase:** 11-async-and-tokio
//! **Konsep:** `tokio::fs`, `AsyncBufReadExt`/`AsyncWriteExt`, buffering, error I/O
//! **Prasyarat:** `tokio11`
//! **Jalankan:** `cargo run --example tokio12`
//! **Hasil belajar:** kamu bisa membaca/menulis file tanpa memblokir runtime,
//! dan tahu kapan buffering penting.
//!
//! ## Penjelasan
//!
//! `tokio::fs` membungkus operasi file system dengan cara menjalankannya di
//! thread pool blocking di balik layar — karena file system di Linux **tidak**
//! punya API async yang sesungguhnya (berbeda dari socket).
//!
//! Konsekuensi praktis:
//!
//! - Jangan memanggil `tokio::fs` untuk operasi super kecil dalam jumlah sangat
//!   besar; overhead thread pool bisa lebih mahal daripada `std::fs` biasa.
//! - Untuk membaca baris demi baris, pakai `BufReader` + `AsyncBufReadExt::lines`.
//! - Untuk menulis banyak baris, pakai `BufWriter` + `AsyncWriteExt::write_all`,
//!   lalu `flush()`.
//! - Selalu tangani `io::Error` (file tidak ada, permission, disk penuh).
//!
//! Contoh ini menulis file sementara di `target/` (bukan di kode sumber!), lalu
//! membacanya kembali baris per baris, menghitung kata, dan menghapusnya.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! menulis  : 3 baris ke target/tokio12-demo.txt
//! baris    : "alpha beta"
//! baris    : "gamma delta"
//! baris    : "epsilon"
//! total    : 5 kata, 31 byte
//! dibersihkan: true
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `flush()` pada `BufWriter` dan panggil `read_to_string` sebelum
//!    writer di-drop. Sebagian data mungkin belum tertulis — buffering itu nyata.
//! 2. Ganti `read_to_string` dengan membaca dalam potongan 8 byte memakai
//!    `read_buf`, lalu bandingkan hasilnya.
//! 3. Coba baca file yang tidak ada dan tangani errornya dengan `match` pada
//!    `ErrorKind::NotFound`.
//!
//! ## Latihan
//!
//! Buat fungsi `async fn jumlah_kata(path: &str) -> std::io::Result<usize>` yang
//! membaca file baris per baris dengan `BufReader`, lalu panggil pada dua file
//! berbeda secara bersamaan dengan `join!`.
//!
//! ## Kesalahan umum
//!
//! Memakai `std::fs` di dalam `async fn` untuk file besar. Itu memblokir thread
//! runtime (sama seperti `std::thread::sleep`). Selalu gunakan `tokio::fs` di
//! dalam jalur async, atau pindahkan ke `spawn_blocking`.

use std::path::Path;
use tokio::fs::{self, File};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter};

#[tokio::main]
async fn main() {
    let path = Path::new("target/tokio12-demo.txt");

    // Pastikan direktori tujuan ada (target/ biasanya sudah ada).
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .await
            .expect("gagal membuat direktori");
    }

    let baris = ["alpha beta", "gamma delta", "epsilon"];

    // Tulis dengan buffering.
    let file = File::create(path).await.expect("gagal membuat file");
    let mut writer = BufWriter::new(file);
    for b in baris {
        writer
            .write_all(format!("{b}\n").as_bytes())
            .await
            .expect("gagal menulis");
    }
    // flush() memaksa buffer tertulis ke OS.
    writer.flush().await.expect("gagal flush");
    println!("menulis  : {} baris ke {}", baris.len(), path.display());

    // Baca baris per baris (streaming, tidak memuat seluruh file).
    let file = File::open(path).await.expect("gagal membuka file");
    let reader = BufReader::new(file);
    let mut lines = reader.lines();
    let mut total_kata = 0;

    while let Some(line) = lines.next_line().await.expect("gagal membaca") {
        println!("baris    : {line:?}");
        total_kata += line.split_whitespace().count();
    }

    let ukuran = fs::metadata(path).await.expect("gagal metadata").len();
    println!("total    : {total_kata} kata, {ukuran} byte");

    // Bersihkan.
    let terhapus = fs::remove_file(path).await.is_ok();
    println!("dibersihkan: {terhapus}");
}
