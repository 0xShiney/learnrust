//! # Lesson 11.08 — Timer: `sleep`, `interval`, `timeout`
//!
//! **Difficulty:** Menengah · **Fase:** 11-async-and-tokio
//! **Konsep:** timer async, `timeout`, `interval`, `MissedTickBehavior`
//! **Prasyarat:** `tokio7`
//! **Jalankan:** `cargo run --example tokio8`
//! **Hasil belajar:** kamu bisa memakai waktu sebagai bagian dari alur async
//! tanpa memblokir task lain.
//!
//! ## Penjelasan
//!
//! `tokio::time::sleep(d)` **tidak** memblokir thread: ia menyerahkan kendali ke
//! runtime dan dibangunkan kembali ketika timer habis. Bandingkan dengan
//! `std::thread::sleep` yang menghentikan thread (dan semua task di dalamnya).
//!
//! - `sleep(d).await` → menunggu sekali.
//! - `interval(d)` → tick berulang; `interval.tick().await` di dalam loop.
//! - `timeout(d, future)` → menjalankan future dengan batas waktu, mengembalikan
//!   `Result<T, Elapsed>`.
//! - `Instant::now()` dari `tokio::time` mengikuti jam runtime (bisa dimanipulasi
//!   di test dengan `start_paused`).
//!
//! `interval` secara default memakai `Burst`: bila tick tertinggal, tick-tick
//! berikutnya langsung dieksekusi untuk mengejar. Atur `MissedTickBehavior::Skip`
//! bila kamu tidak ingin ledakan tick setelah task lambat.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! sleep   : selesai setelah ~50 ms
//! timeout : Err(Elapsed)
//! timeout : Ok(42)
//! interval: tick 1 (0 ms)
//! interval: tick 2 (~30 ms)
//! interval: tick 3 (~60 ms)
//! ```
//!
//! Angka waktu bisa sedikit bergeser; yang penting selisihnya ~30 ms per tick.
//!
//! ## Eksperimen
//!
//! 1. Ganti `timeout(20ms, kerja(50ms))` menjadi `timeout(100ms, ...)` dan lihat
//!    hasilnya `Ok`.
//! 2. Ganti `MissedTickBehavior::Skip` menjadi `Burst` lalu tambahkan
//!    `sleep(80ms)` di dalam loop; amati tick mengejar ketinggalan.
//! 3. Ganti `tokio::time::sleep` dengan `std::thread::sleep` di dalam
//!    `tokio::join!` dan ukur: total waktu bertambah karena thread diblokir.
//!
//! ## Latihan
//!
//! Buat "monitor" yang memeriksa status setiap 50 ms dan berhenti setelah 3 kali
//! pemeriksaan atau ketika timeout total 500 ms tercapai (pakai `timeout` di luar
//! loop `interval`).
//!
//! ## Kesalahan umum
//!
//! Memakai `interval` tanpa memanggil `.tick().await` di dalam loop. Loop akan
//! berjalan secepat mungkin tanpa jeda (`interval` tidak "menjalankan" apa pun
//! sendiri). Selalu tunggu tick pertama sebelum loop bila kamu tidak ingin
//! eksekusi segera.

use std::time::{Duration, Instant};
use tokio::time::{MissedTickBehavior, interval, sleep, timeout};

async fn kerja(ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    42
}

#[tokio::main]
async fn main() {
    // 1. sleep tidak memblokir thread.
    let mulai = Instant::now();
    sleep(Duration::from_millis(50)).await;
    println!(
        "sleep   : selesai setelah ~{} ms",
        mulai.elapsed().as_millis()
    );

    // 2. timeout: future yang lebih lambat dari batas -> Err(Elapsed).
    match timeout(Duration::from_millis(20), kerja(50)).await {
        Ok(v) => println!("timeout : Ok({v})"),
        Err(e) => println!("timeout : Err({e})"),
    }

    // Future yang lebih cepat dari batas -> Ok.
    match timeout(Duration::from_millis(100), kerja(10)).await {
        Ok(v) => println!("timeout : Ok({v})"),
        Err(_) => println!("timeout : gagal"),
    }

    // 3. interval: tick berkala. Skip mencegah burst bila tertinggal.
    let mut tik = interval(Duration::from_millis(30));
    tik.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let awal = Instant::now();
    for i in 1..=3 {
        tik.tick().await;
        println!("interval: tick {i} ({} ms)", awal.elapsed().as_millis());
    }
}
