//! # Lesson 11.01 — Kenapa async ada, dan kenapa future itu lazy
//!
//! **Difficulty:** Menengah · **Fase:** 11-async-and-tokio
//! **Konsep:** masalah I/O blocking, future, lazy evaluation
//! **Prasyarat:** fase 10
//! **Jalankan:** `cargo run --example tokio1`
//! **Hasil belajar:** kamu bisa menjelaskan masalah yang diselesaikan async, dan
//! membuktikan sendiri bahwa future **tidak** berjalan sampai di-`await`.
//!
//! ## Masalah yang diselesaikan async
//!
//! Bayangkan server yang melayani 10.000 koneksi. Setiap koneksi sebagian besar
//! waktunya **menunggu** (data belum datang). Model thread-per-connection butuh
//! 10.000 thread OS — masing-masing memakan stack dan biaya context switch.
//!
//! Async memecahkan ini: satu thread bisa menangani ribuan tugas, karena saat
//! satu tugas menunggu, runtime memindahkan thread itu ke tugas lain yang siap.
//!
//! Kuncinya: **async hanya hemat untuk pekerjaan yang menunggu** (I/O, timer,
//! network). Untuk komputasi berat, async tidak membantu sama sekali — itu kerja
//! CPU yang butuh core tambahan (`spawn_blocking`, lesson 11).
//!
//! ## Future itu lazy
//!
//! `async fn` mengembalikan future: sebuah **nilai** yang berisi rencana kerja.
//! Tidak ada yang dieksekusi saat future dibuat. Future baru bergerak ketika ada
//! yang **poll**: `.await`, `tokio::spawn`, atau `block_on`.
//!
//! Itu sebabnya contoh di bawah tidak mencetak apa pun dari future pertama: ia
//! dibuat lalu dibuang tanpa pernah di-poll.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! future dibuat, tapi tidak ada yang berjalan
//! (tidak ada output dari future yang tidak di-await)
//! mulai await...
//! hasil: kerja 1 selesai
//! sekuensial butuh sekitar 100 ms
//! ```
//!
//! Angka durasi bervariasi; yang penting ~2x dari satu `sleep` karena `await`
//! berurutan.
//!
//! ## Eksperimen
//!
//! 1. Hapus `drop(future);` dan ganti dengan `future.await;`. Sekarang muncul
//!    "kerja 0 selesai" — bukti bahwa polling menjalankan pekerjaan.
//! 2. Ubah durasi `kerja("1", 50)` menjadi 500 ms dan amati durasi total naik.
//! 3. Tambahkan `println!` di awal dan akhir fungsi `kerja`, lalu buat future
//!    tanpa di-await. Tidak ada satu pun `println!` yang muncul.
//!
//! ## Latihan
//!
//! Buat tiga future `kerja` dengan durasi 30, 60, 90 ms. Jalankan dengan `.await`
//! berurutan dan ukur totalnya. Simpan hasil pengukuran; bandingkan nanti di
//! `tokio6` saat memakai `join!`.
//!
//! ## Kesalahan umum
//!
//! Membuat future lalu lupa menunggunya:
//! `kerja("a", 10);` tanpa `.await` menghasilkan warning
//! `unused implementer of 'Future' that must be used`. Ini bukan bug compiler —
//! memang tidak ada yang dijalankan.

use std::time::{Duration, Instant};
use tokio::time::sleep;

/// Fungsi async: mengembalikan future, bukan menjalankan isinya.
async fn kerja(nama: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{nama} selesai")
}

#[tokio::main]
async fn main() {
    // 1. Future dibuat — perhatikan tidak ada output.
    let future = kerja("tidak dijalankan", 10);
    println!("future dibuat, tapi tidak ada yang berjalan");

    // Dibuang tanpa di-poll: tidak ada efek sama sekali.
    drop(future);
    println!("(tidak ada output dari future yang tidak di-await)");

    // 2. Sekarang kita poll dengan `.await`.
    println!("mulai await...");
    let mulai = Instant::now();
    let hasil1 = kerja("kerja 1", 50).await;
    println!("hasil: {hasil1}");

    // 3. Await kedua berjalan SETELAH yang pertama selesai: total ~100 ms.
    let _hasil2 = kerja("kerja 2", 50).await;
    println!(
        "sekuensial butuh sekitar {} ms",
        mulai.elapsed().as_millis()
    );
}
