//! # Lesson 11.11 — Kerja CPU-bound dan `spawn_blocking`
//!
//! **Difficulty:** Lanjutan · **Fase:** 11-async-and-tokio
//! **Konsep:** blocking vs async, `spawn_blocking`, batas worker, CPU vs I/O
//! **Prasyarat:** `tokio10`
//! **Jalankan:** `cargo run --example tokio11`
//! **Hasil belajar:** kamu bisa menjelaskan kenapa async **tidak** mempercepat
//! kerja CPU, dan memindahkannya ke tempat yang tepat.
//!
//! ## Penjelasan
//!
//! Async cocok untuk pekerjaan yang **menunggu**. Kerja CPU (hashing, parsing
//! besar, kompresi, image processing) tidak menunggu apa pun — ia hanya butuh
//! waktu CPU. Menjalankannya di task async akan **memblokir thread runtime**,
//! sehingga task I/O lain ikut tertahan.
//!
//! Solusi di Tokio:
//!
//! | Alat | Untuk |
//! | --- | --- |
//! | `tokio::task::spawn_blocking(f)` | kerja berat/panggilan API blocking, dijalankan di thread pool khusus |
//! | `std::thread::spawn` | kerja sangat panjang yang tidak butuh runtime |
//! | `rayon` (crate lain) | paralelisme data CPU (`par_iter`) |
//!
//! `spawn_blocking` mengembalikan `JoinHandle` seperti `spawn`, tapi dijalankan
//! di pool thread blocking (default ~512). Jangan menyalahgunakannya untuk
//! pekerjaan I/O yang sudah async.
//!
//! Contoh ini mengukur dua hal: (a) kerja CPU di dalam task async membuat task
//! lain menunggu, (b) dengan `spawn_blocking`, task lain tetap jalan.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! [inline] tick 1 tertunda oleh kerja CPU
//! [inline] tick 2 tertunda oleh kerja CPU
//! [inline] kerja CPU selesai ~... ms
//! [blocking] tick 1 tetap tepat waktu
//! [blocking] tick 2 tetap tepat waktu
//! [blocking] hasil ~... ms
//! ```
//!
//! Angka waktu bergantung mesin, tapi pola "tetap tepat waktu" vs "tertunda"
//! selalu terlihat.
//!
//! ## Eksperimen
//!
//! 1. Perbesar beban CPU 10x dan amati perbedaan pola makin jelas.
//! 2. Ganti `spawn_blocking` dengan `tokio::spawn` untuk kerja CPU. Task I/O
//!    kembali tertunda — bukti bahwa `spawn` saja tidak cukup.
//! 3. Jalankan `spawn_blocking` 20 kali bersamaan dan ukur total waktu; bandingkan
//!    dengan `spawn` biasa. Perhatikan keduanya memakai core yang tersedia.
//!
//! ## Latihan
//!
//! Buat fungsi `hash_berat(data: &[u8]) -> u64` yang melakukan banyak iterasi,
//! lalu jalankan 4 kali dengan `spawn_blocking` dan ukur total waktunya
//! dibandingkan versi sekuensial.
//!
//! ## Kesalahan umum
//!
//! Memakai `tokio::spawn` untuk fungsi blocking pihak ketiga (mis. library yang
//! memakai I/O blocking). Runtime tetap "sibuk" karena thread-nya diblokir.
//! Bungkus dengan `spawn_blocking`. Tanda masalahnya: throughput turun drastis
//! saat beban naik, padahal CPU tidak penuh.

use std::time::{Duration, Instant};
use tokio::time::{MissedTickBehavior, interval, sleep};

/// Kerja CPU murni (tanpa menunggu apa pun).
fn hitung_berat(n: u64) -> u64 {
    let mut x = 0u64;
    for i in 0..n {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(i);
    }
    x
}

#[tokio::main]
async fn main() {
    // --- 1. Kerja CPU langsung di task async ---
    let tik = tokio::spawn(async {
        let mut iv = interval(Duration::from_millis(10));
        iv.set_missed_tick_behavior(MissedTickBehavior::Delay);
        for i in 1..=2 {
            iv.tick().await;
            println!("[inline] tick {i} tertunda oleh kerja CPU");
        }
    });

    let mulai = Instant::now();
    let hasil_inline = hitung_berat(30_000_000);
    sleep(Duration::from_millis(5)).await; // beri kesempatan tick berjalan
    println!(
        "[inline] kerja CPU selesai ~{} ms (hasil {})",
        mulai.elapsed().as_millis(),
        hasil_inline % 100
    );
    tik.await.expect("tick gagal");

    // --- 2. Kerja CPU di spawn_blocking ---
    let tik2 = tokio::spawn(async {
        let mut iv = interval(Duration::from_millis(10));
        iv.set_missed_tick_behavior(MissedTickBehavior::Delay);
        for i in 1..=2 {
            iv.tick().await;
            println!("[blocking] tick {i} tetap tepat waktu");
        }
    });

    let mulai = Instant::now();
    let hasil = tokio::task::spawn_blocking(|| hitung_berat(30_000_000))
        .await
        .expect("spawn_blocking gagal");
    println!(
        "[blocking] hasil ~{} ms ({})",
        mulai.elapsed().as_millis(),
        hasil % 100
    );
    tik2.await.expect("tick gagal");
}
