//! # Lesson 11.09 — Channel async dan backpressure
//!
//! **Difficulty:** Lanjutan · **Fase:** 11-async-and-tokio
//! **Konsep:** `tokio::sync::mpsc`, bounded vs unbounded, backpressure, `watch`
//! **Prasyarat:** `tokio8`
//! **Jalankan:** `cargo run --example tokio9`
//! **Hasil belajar:** kamu bisa memilih jenis channel yang tepat dan menjelaskan
//! kenapa bounded channel mencegah memori meledak.
//!
//! ## Penjelasan
//!
//! `std::sync::mpsc` **tidak** boleh dipakai di async: `recv()` memblokir thread
//! runtime. Gunakan `tokio::sync::mpsc` yang menyediakan `recv().await`.
//!
//! | Jenis | `send().await` | Backpressure | Risiko |
//! | --- | --- | --- | --- |
//! | `channel(cap)` (bounded) | menunggu bila penuh | ya | producer & consumer di task sama → deadlock |
//! | `unbounded_channel()` | tidak pernah menunggu | tidak | memori bisa membengkak |
//!
//! **Backpressure** = producer dipaksa melambat karena consumer belum siap. Ini
//! fitur, bukan bug: tanpa itu, producer cepat + consumer lambat = antrean tanpa
//! batas yang akhirnya kehabisan memori.
//!
//! Varian lain di `tokio::sync`:
//!
//! - `oneshot` — satu nilai sekali (request/response).
//! - `watch` — nilai terbaru, pembaca selalu mendapat yang terkini (config/state).
//! - `broadcast` — banyak penerima, masing-masing mendapat semua pesan (event).
//! - `mpsc::Sender::reserve()` — dapat izin kirim sebelum data siap.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! bounded : diterima 1
//! bounded : diterima 2
//! bounded : diterima 3
//! bounded : selesai
//! capacity: 2 -> producer menunggu saat penuh (4 pesan)
//! watch   : nilai terbaru = 3
//! oneshot : Ok("pong")
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah kapasitas menjadi 1 dan tambahkan `sleep` di consumer. Producer
//!    terlihat menunggu (waktu total naik) — itu backpressure.
//! 2. Ganti `mpsc::channel(2)` dengan `unbounded_channel()` lalu kirim 1000 pesan
//!    tanpa consumer. Channel tetap menerima semuanya (memori tumbuh).
//! 3. Buat producer dan consumer di **satu task** dengan channel kapasitas 1 yang
//!    penuh → deadlock. Buktikan bahwa keduanya harus task terpisah (atau
//!    `spawn` consumer).
//!
//! ## Latihan
//!
//! Buat pipeline: producer mengirim 10 angka ke channel kapasitas 3, worker
//! mengalikan 2 lalu meneruskan ke channel kedua, main mencetak hasil sampai
//! channel tertutup. Pastikan tidak ada deadlock.
//!
//! ## Kesalahan umum
//!
//! Menahan `Sender` di dalam task yang sama dengan `Receiver` lalu menunggu
//! channel kosong. Karena `Sender` tidak pernah di-drop, `recv()` tidak pernah
//! mengembalikan `None`, dan producer yang menunggu slot penuh akan menggantung.
//! Pastikan pengirim di-drop (`drop(tx)`) setelah selesai mengirim.

use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    // --- Bounded channel + consumer di task terpisah ---
    let (tx, mut rx) = mpsc::channel::<u32>(2);

    let producer = tokio::spawn(async move {
        for i in 1..=3 {
            // `.await` di sini bisa menunggu bila channel penuh (backpressure).
            if tx.send(i).await.is_err() {
                break;
            }
        }
        // `tx` di-drop di sini -> receiver melihat None setelah pesan habis.
    });

    while let Some(nilai) = rx.recv().await {
        println!("bounded : diterima {nilai}");
    }
    producer.await.expect("producer gagal");
    println!("bounded : selesai");

    // --- Kapasitas 2: producer menunggu saat penuh ---
    let (tx2, mut rx2) = mpsc::channel::<u32>(2);
    let prod2 = tokio::spawn(async move {
        for i in 1..=4 {
            tx2.send(i).await.expect("kirim gagal");
        }
    });
    // Consumer lambat: producer terpaksa menunggu.
    let mut jumlah = 0;
    while rx2.recv().await.is_some() {
        jumlah += 1;
        sleep(Duration::from_millis(5)).await;
    }
    prod2.await.expect("producer 2 gagal");
    println!("capacity: 2 -> producer menunggu saat penuh ({jumlah} pesan)");

    // --- watch: hanya nilai terbaru yang penting ---
    let (tx_watch, rx_watch) = watch::channel(0);
    for i in 1..=3 {
        tx_watch.send(i).expect("watch send gagal");
    }
    println!("watch   : nilai terbaru = {}", *rx_watch.borrow());

    // --- oneshot: satu request, satu response ---
    let (tx_oneshot, rx_oneshot) = oneshot::channel::<&'static str>();
    tokio::spawn(async move {
        let _ = tx_oneshot.send("pong");
    });
    println!("oneshot : {:?}", rx_oneshot.await);
}
