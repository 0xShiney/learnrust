//! # Lesson 11.06 — `tokio::join!` dan konkurensi
//!
//! **Difficulty:** Menengah · **Fase:** 11-async-and-tokio
//! **Konsep:** concurrent vs sequential, `join!`, `try_join!`, pengukuran waktu
//! **Prasyarat:** `tokio5`
//! **Jalankan:** `cargo run --example tokio6`
//! **Hasil belajar:** kamu bisa membuktikan dengan pengukuran bahwa `join!`
//! menjalankan future **bersamaan** pada satu task, dan tahu kapan itu tepat.
//!
//! ## Penjelasan
//!
//! `join!(a, b, c)` mem-poll ketiganya bergantian dalam satu task sampai semua
//! selesai, lalu mengembalikan tuple hasilnya. Ia **tidak** membuat task baru
//! dan tidak memerlukan `Send`/`'static`.
//!
//! Perbedaan waktu sangat mudah dibuktikan:
//!
//! ```text
//! let a = kerja(50).await;   // 50 ms
//! let b = kerja(50).await;   // + 50 ms  -> total 100 ms
//!
//! let (a, b) = tokio::join!(kerja(50), kerja(50));  // total ~50 ms
//! ```
//!
//! Varian penting:
//!
//! | Makro | Mengembalikan | Selesai saat |
//! | --- | --- | --- |
//! | `join!` | tuple hasil | semua selesai |
//! | `try_join!` | `Result<tuple, E>` | salah satu error (fail fast) |
//! | `select!` | satu hasil | yang pertama selesai (tokio7) |
//!
//! Batasan: `join!` menunggu **semua**. Kalau satu future menggantung, semuanya
//! menggantung — gunakan `timeout` (tokio8) atau `spawn` + `abort`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! sekuensial : 2 hasil, ~100 ms
//! join!      : 2 hasil, ~50 ms
//! try_join!  : Ok(30)
//! try_join!  : Err("gagal di b")
//! tiga future : ~60 ms
//! ```
//!
//! Angka waktu bisa sedikit lebih besar dari nominal (50/100) karena overhead
//! timer; yang penting rasionya ~2x.
//!
//! ## Eksperimen
//!
//! 1. Tambahkan future ketiga dengan `sleep(200ms)` di dalam `join!`. Total
//!    waktu mengikuti yang paling lambat (~200ms), bukan jumlah semuanya.
//! 2. Ubah `try_join!` agar kedua future sukses. Hasilnya `Ok((.., ..))` —
//!    perhatikan tipe hasilnya tuple, bukan `Option`.
//! 3. Bandingkan `join!` dengan dua `spawn` + `await` handle. Hasil serupa, tapi
//!    `spawn` menambah syarat `Send + 'static` dan memungkinan paralelisme CPU.
//!
//! ## Latihan
//!
//! Simulasikan endpoint yang butuh 3 panggilan: `baca_user` (40 ms),
//! `baca_keranjang` (60 ms), dan `baca_rekomendasi` (80 ms). Jalankan sekuensial
//! lalu dengan `join!`, dan catat kedua durasinya.
//!
//! ## Kesalahan umum
//!
//! Menulis `join!` tetapi lupa `.await` pada hasilnya:
//! `tokio::join!(a, b);` menghasilkan warning "unused must_use" dan tidak ada
//! yang dijalankan. Pastikan `let (a, b) = tokio::join!(...);`.

use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn kerja(nama: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{nama} selesai")
}

async fn bisa_gagal(nilai: u32) -> Result<u32, String> {
    sleep(Duration::from_millis(10)).await;
    if nilai == 0 {
        Err(String::from("gagal di b"))
    } else {
        Ok(nilai)
    }
}

#[tokio::main]
async fn main() {
    // --- Sequential ---
    let mulai = Instant::now();
    let a = kerja("a", 50).await;
    let b = kerja("b", 50).await;
    println!(
        "sekuensial : 2 hasil, ~{} ms ({a}, {b})",
        mulai.elapsed().as_millis()
    );

    // --- Concurrent dengan join! ---
    let mulai = Instant::now();
    let (a, b) = tokio::join!(kerja("a", 50), kerja("b", 50));
    println!(
        "join!      : 2 hasil, ~{} ms ({a}, {b})",
        mulai.elapsed().as_millis()
    );

    // --- try_join!: berhenti pada error pertama ---
    let cepat = tokio::try_join!(bisa_gagal(10), bisa_gagal(20));
    println!("try_join!  : {:?}", cepat);

    let gagal = tokio::try_join!(bisa_gagal(10), bisa_gagal(0));
    println!("try_join!  : {:?}", gagal);

    // --- Tiga future: waktu = yang paling lambat ---
    let mulai = Instant::now();
    let (_x, _y, _z) = tokio::join!(kerja("x", 20), kerja("y", 60), kerja("z", 40));
    println!("tiga future : ~{} ms", mulai.elapsed().as_millis());
}
