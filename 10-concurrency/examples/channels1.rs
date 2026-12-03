//! # Lesson 10.02 — Message passing dengan channel
//!
//! **Difficulty:** Menengah · **Fase:** 10-concurrency
//! **Konsep:** `mpsc::channel`, `Sender`/`Receiver`, `send`, `recv`, `try_recv`
//! **Prasyarat:** `threads1`
//! **Jalankan:** `cargo run --example channels1`
//! **Hasil belajar:** kamu bisa memakai channel untuk mengirim data antar-thread
//! tanpa shared state, dan tahu kapan `recv` memblokir.
//!
//! ## Penjelasan
//!
//! Slogan Go berlaku di Rust juga: *"don't communicate by sharing memory; share
//! memory by communicating"*. Channel memindahkan **kepemilikan** data ke thread
//! lain, sehingga tidak ada data yang diakses bersamaan.
//!
//! `mpsc` = multi-producer, single-consumer:
//!
//! - `tx.clone()` membuat pengirim tambahan; `Receiver` hanya satu.
//! - `tx.send(v)` mengembalikan `Err` bila receiver sudah di-drop.
//! - `rx.recv()` **memblokir** sampai ada pesan atau semua pengirim di-drop.
//! - `rx.try_recv()` mengembalikan `Err(TryRecvError::Empty)` bila belum ada
//!   pesan, atau `Disconnected` bila semua pengirim hilang.
//! - `for msg in rx` berhenti otomatis ketika semua `Sender` di-drop.
//!
//! Channel di standard library **unbounded**: `send` tidak memblokir. Bila
//! producer jauh lebih cepat dari consumer, memori bisa membengkak — itulah
//! masalah *backpressure* yang diselesaikan `tokio::sync::mpsc` dengan
//! `channel(kapasitas)` (fase 11).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! diterima: hasil 1 dari worker-0
//! diterima: hasil 2 dari worker-1
//! diterima: hasil 3 dari worker-0
//! diterima: hasil 4 dari worker-1
//! total    : 4 pesan
//! try_recv : Err("receiving on an empty and disconnected channel")
//! ```
//!
//! Urutan pesan **tidak deterministik** karena bergantung pada penjadwalan thread.
//!
//! ## Eksperimen
//!
//! 1. Hapus `drop(tx)` setelah spawn. Loop `for msg in rx` menggantung karena
//!    masih ada pengirim yang hidup (variabel `tx` di `main`).
//! 2. Tambahkan `thread::sleep` pada salah satu worker dan amati urutan berubah.
//! 3. Ganti `for msg in rx` dengan `while let Ok(msg) = rx.try_recv()` dan
//!    tambahkan sleep; sebagian pesan mungkin terlewat karena loop berhenti saat
//!    `Empty`.
//!
//! ## Latihan
//!
//! Buat pipeline dua tahap: tahap 1 mengirim angka 1..=10, tahap 2 menerima,
//! mengkuadratkan, dan mengirim ke `main` lewat channel kedua.
//!
//! ## Kesalahan umum
//!
//! Lupa bahwa `recv()` memblokir, lalu memanggilnya di dalam loop yang juga
//! melakukan pekerjaan lain. Akibatnya program "macet" menunggu pesan yang tidak
//! akan datang. Gunakan `try_recv` untuk polling, atau `recv_timeout` untuk batas
//! waktu.

use std::sync::mpsc;
use std::thread;

fn main() {
    // mpsc::channel mengembalikan (Sender, Receiver).
    let (tx, rx) = mpsc::channel::<String>();

    let mut handles = Vec::new();

    for id in 0..2 {
        // Setiap worker mendapat salinan Sender.
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            for n in 1..=2 {
                // `send` memindahkan String ke channel.
                let pesan = format!("hasil {n} dari worker-{id}");
                if tx.send(pesan).is_err() {
                    return; // receiver sudah hilang
                }
            }
        }));
    }

    // Penting: drop Sender asli agar loop `for` di bawah bisa berhenti.
    drop(tx);

    let mut jumlah = 0;
    // Iterasi berakhir ketika semua Sender di-drop.
    for msg in rx {
        println!("diterima: {msg}");
        jumlah += 1;
    }

    for h in handles {
        h.join().expect("worker gagal");
    }
    println!("total    : {jumlah} pesan");

    // Channel yang sudah tertutup: try_recv mengembalikan Disconnected.
    let (tx2, rx2) = mpsc::channel::<i32>();
    drop(tx2);
    println!("try_recv : {:?}", rx2.try_recv().map_err(|e| e.to_string()));
}
