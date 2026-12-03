//! # Lesson 11.10 — Shared state async: `tokio::sync::Mutex`
//!
//! **Difficulty:** Lanjutan · **Fase:** 11-async-and-tokio
//! **Konsep:** `tokio::sync::Mutex`, `RwLock`, `Semaphore`, kenapa bukan `std::sync::Mutex`
//! **Prasyarat:** `tokio9`
//! **Jalankan:** `cargo run --example tokio10`
//! **Hasil belajar:** kamu bisa memilih lock yang tepat di kode async, dan memahami
//! kenapa `std::sync::Mutex` bisa menyebabkan masalah.
//!
//! ## Penjelasan
//!
//! | Lock | Kapan dipakai |
//! | --- | --- |
//! | `std::sync::Mutex` | lock singkat, **tidak ada `.await`** saat guard hidup |
//! | `tokio::sync::Mutex` | perlu menahan lock melewati `.await` |
//! | `tokio::sync::RwLock` | banyak pembaca async |
//! | `Semaphore` | membatasi jumlah operasi bersamaan (bukan melindungi data) |
//!
//! Kenapa `std::sync::Mutex` berbahaya di async? Karena guard-nya tidak `Send`
//! dan menahannya melewati `.await` bisa memblokir thread runtime: task lain di
//! thread yang sama tidak bisa berjalan.
//!
//! `tokio::sync::Mutex::lock().await` **menunggu secara async**: kalau lock
//! dipegang task lain, task ini menyerahkan kendali ke runtime.
//!
//! **Sering lebih baik:** jangan berbagi lock sama sekali. Gunakan channel
//! (tokio9) dan biarkan satu task memiliki data — itu menghilangkan kebutuhan
//! lock dan menghindari deadlock.
//!
//! `Semaphore` sangat berguna untuk membatasi konkurensi, mis. maksimal 4 request
//! HTTP bersamaan.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! mutex   : counter = 3000
//! rwlock  : pembaca = 2, nilai 1
//! semaphore: maksimal 2 operasi bersamaan
//! semaphore: selesai 6 tugas dalam ~90 ms
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `tokio::sync::Mutex` dengan `std::sync::Mutex`, lalu pegang guard
//!    melewati `sleep().await`. Program tetap kompilasi (karena satu task), tapi
//!    coba dengan `tokio::spawn` + `join!` dari beberapa task: muncul error
//!    "future is not Send" atau perilaku lambat.
//! 2. Ubah `Semaphore::new(2)` menjadi 4 dan ukur durasi total — seharusnya
//!    lebih cepat.
//! 3. Hapus `drop(permit)` eksplisit (biarkan RAII) dan pastikan perilakunya sama.
//!
//! ## Latihan
//!
//! Buat 10 tugas yang masing-masing butuh 100 ms, tetapi jalankan maksimal 3
//! sekaligus memakai `Semaphore`. Cetak urutan mulai/selesai dan total waktunya.
//!
//! ## Kesalahan umum
//!
//! Deadlock karena task A memegang lock 1 dan menunggu lock 2, sementara task B
//! sebaliknya. Ini tetap mungkin terjadi di async. Aturan pencegahan sama seperti
//! fase 10: tetapkan urutan lock global, atau hindari lock ganda.

use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, RwLock, Semaphore};
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    // --- Mutex async ---
    let counter = Arc::new(Mutex::new(0u32));
    let mut tasks = Vec::new();
    for _ in 0..3 {
        let counter = Arc::clone(&counter);
        tasks.push(tokio::spawn(async move {
            for _ in 0..1000 {
                // Guard hidup hanya selama statement; tidak ada await di dalamnya.
                *counter.lock().await += 1;
            }
        }));
    }
    for t in tasks {
        t.await.expect("task gagal");
    }
    println!("mutex   : counter = {}", *counter.lock().await);

    // --- RwLock async ---
    let data = Arc::new(RwLock::new(1u32));
    let pembaca = {
        let data = Arc::clone(&data);
        tokio::spawn(async move { *data.read().await })
    };
    let pembaca2 = {
        let data = Arc::clone(&data);
        tokio::spawn(async move { *data.read().await })
    };
    let (a, b) = tokio::join!(pembaca, pembaca2);
    println!(
        "rwlock  : pembaca = 2, nilai {}",
        a.unwrap() + b.unwrap() - 1
    );

    // --- Semaphore: batasi konkurensi ---
    let sem = Arc::new(Semaphore::new(2));
    let mulai = Instant::now();
    let mut tugas = Vec::new();
    for i in 0..6 {
        let sem = Arc::clone(&sem);
        tugas.push(tokio::spawn(async move {
            // `acquire` menunggu giliran; permit dilepas saat di-drop.
            let permit = sem.acquire().await.expect("semaphore tertutup");
            sleep(Duration::from_millis(30)).await;
            drop(permit);
            i
        }));
    }
    let mut selesai = 0;
    for t in tugas {
        if t.await.is_ok() {
            selesai += 1;
        }
    }
    println!("semaphore: maksimal 2 operasi bersamaan");
    println!(
        "semaphore: selesai {selesai} tugas dalam ~{} ms",
        mulai.elapsed().as_millis()
    );
}
