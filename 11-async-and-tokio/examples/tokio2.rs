//! # Lesson 11.02 — `async fn` dan `.await`
//!
//! **Difficulty:** Menengah · **Fase:** 11-async-and-tokio
//! **Konsep:** `async fn`, `.await`, state machine, eksekusi sekuensial
//! **Prasyarat:** `tokio1`
//! **Jalankan:** `cargo run --example tokio2`
//! **Hasil belajar:** kamu bisa menulis fungsi async yang saling memanggil, dan
//! menjelaskan mengapa `await` berurutan berarti **sequential**.
//!
//! ## Penjelasan
//!
//! `async fn f() -> T` setara dengan `fn f() -> impl Future<Output = T>`.
//! Pemanggilnya harus `.await` untuk mendapat `T`.
//!
//! Di dalam fungsi async, `.await` berarti: "kalau future ini belum siap,
//! kembalikan kendali ke runtime; nanti lanjutkan dari titik ini". Compiler
//! mengubah fungsi async menjadi **state machine** — inilah sebabnya kamu bisa
//! menyimpan "posisi" di tengah fungsi.
//!
//! Konsekuensi penting: `a().await; b().await;` menjalankan `a` **sampai selesai**
//! baru `b`. Ini sequential, bukan concurrent. Banyak pemula mengira `async`
//! otomatis paralel — tidak.
//!
//! Untuk concurrent, future harus **dijalankan bersamaan**: `join!` (tokio6),
//! `spawn` (tokio5), atau `FuturesUnordered`.
//!
//! Fungsi async juga boleh mengembalikan `Result`; `?` bekerja seperti biasa.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! ambil data   : 42
//! langkah 1    : harga 100
//! langkah 2    : pajak 11
//! total        : 111
//! sekuensial   : ~90 ms (30+30+30)
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `ambil_data(1).await` menjadi dua panggilan berurutan dengan
//!    `sleep(30)`. Totalnya bertambah, bukan berkurang.
//! 2. Buat `async fn gagal() -> Result<u32, String> { Err("gagal".into()) }` dan
//!    pakai `?` di dalam fungsi async lain. Perhatikan bahwa `?` bekerja sama
//!    seperti di fungsi biasa.
//! 3. Coba panggil `.await` di luar fungsi async (mis. di `fn main` biasa).
//!    Error: `'await' is only allowed inside async functions`.
//!
//! ## Latihan
//!
//! Buat dua fungsi async `baca_user(id)` dan `baca_pesanan(id)` yang masing-masing
//! `sleep(20ms)`. Panggil berurutan dan ukur totalnya, lalu catat hasilnya untuk
//! dibandingkan dengan versi `join!` di `tokio6`.
//!
//! ## Kesalahan umum
//!
//! Memakai `std::thread::sleep` di dalam `async fn`. Itu **memblokir thread
//! runtime**, sehingga task lain tidak bisa berjalan. Selalu gunakan
//! `tokio::time::sleep`. Gejalanya: program benar tapi lambat/tersendat saat
//! banyak task.

use std::time::{Duration, Instant};
use tokio::time::sleep;

/// Fungsi async dengan return value biasa.
async fn ambil_data(id: u32) -> u32 {
    sleep(Duration::from_millis(10)).await;
    id * 42
}

/// Fungsi async yang memanggil fungsi async lain dan memakai `?`-style Result.
async fn hitung_total(id: u32) -> Result<u32, String> {
    let harga = langkah("harga", 100, 30).await;
    let pajak = langkah("pajak", harga / 10 + 1, 30).await;
    if id == 0 {
        return Err(String::from("id 0 tidak valid"));
    }
    println!("langkah 1    : harga {harga}");
    println!("langkah 2    : pajak {pajak}");
    Ok(harga + pajak)
}

/// Helper yang meniru panggilan I/O (menunggu, lalu mengembalikan nilai).
async fn langkah(nama: &str, nilai: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    let _ = nama; // nama hanya untuk dokumentasi
    nilai
}

#[tokio::main]
async fn main() {
    // `.await` mengambil nilai dari future.
    println!("ambil data   : {}", ambil_data(1).await);

    // Dua await berurutan = sequential.
    let mulai = Instant::now();
    let total = hitung_total(7).await.expect("tidak gagal");
    println!("total        : {total}");
    println!(
        "sekuensial   : ~{} ms (30+30+30)",
        mulai.elapsed().as_millis()
    );

    // Dua await berurutan pertama juga menambah waktu.
    let _ = ambil_data(2).await;
    let _ = ambil_data(3).await;
}
