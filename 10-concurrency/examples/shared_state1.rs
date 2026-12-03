//! # Lesson 10.03 — Shared state: `Arc<Mutex>` dan `RwLock`
//!
//! **Difficulty:** Menengah–Lanjutan · **Fase:** 10-concurrency
//! **Konsep:** `Mutex`, `RwLock`, guard, poison, lock granularity
//! **Prasyarat:** `channels1`
//! **Jalankan:** `cargo run --example shared_state1`
//! **Hasil belajar:** kamu bisa memilih antara `Mutex` dan `RwLock`, dan
//! menghindari lock yang ditahan terlalu lama.
//!
//! ## Penjelasan
//!
//! | Tipe | Akses | Cocok untuk |
//! | --- | --- | --- |
//! | `Mutex<T>` | satu penulis/pembaca sekaligus | data yang sering diubah |
//! | `RwLock<T>` | banyak pembaca **atau** satu penulis | data yang sering dibaca |
//!
//! Keduanya membungkus data sehingga **tidak mungkin** mengaksesnya tanpa lock.
//! Itulah keunggulan Rust: lock dan data adalah satu nilai, bukan dua variabel
//! yang bisa lupa dipasangkan.
//!
//! Guard (`MutexGuard`, `RwLockReadGuard`) melepas lock saat di-drop. Simpan
//! dalam scope sesingkat mungkin:
//!
//! ```text
//! {
//!     let mut data = state.lock().unwrap();
//!     data.push(1);
//! }   // lock dilepas di sini
//! hitung_sesuatu();   // tanpa lock
//! ```
//!
//! `RwLock` bisa menyebabkan **writer starvation** bila pembaca terus datang,
//! dan pada banyak kasus `Mutex` biasa justru lebih cepat serta lebih sederhana.
//!
//! Jika thread yang memegang lock panic, lock menjadi *poisoned*. `lock()`
//! mengembalikan `Err`, memberi tahu bahwa datanya mungkin tidak konsisten.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! counter      : 4000
//! pembaca 1    : [1, 2, 3]
//! pembaca 2    : [1, 2, 3]
//! setelah tulis: [1, 2, 3, 4]
//! cache        : Some(1)
//! ```
//!
//! ## Eksperimen
//!
//! 1. Simpan guard `MutexGuard` di variabel lalu panggil `join()` pada thread
//!    yang juga butuh lock itu. Program menggantung (deadlock) — hentikan dengan
//!    `Ctrl+C`.
//! 2. Ganti `Mutex` dengan `RwLock` pada `counter` lalu jalankan 4 penulis.
//!    Bandingkan kodenya; `RwLock` tidak memberi keuntungan bila semua akses
//!    adalah tulis.
//! 3. Buat thread yang panic saat memegang lock, lalu `lock().unwrap()` di thread
//!    lain. Amati error poison.
//!
//! ## Latihan
//!
//! Buat cache bersama `Arc<RwLock<HashMap<String, u64>>>`: 3 thread membaca
//! key yang sama, 1 thread menulis key baru. Pastikan tidak ada panic dan hasil
//! akhirnya konsisten.
//!
//! ## Kesalahan umum
//!
//! Menahan dua lock sekaligus dengan urutan berbeda di dua thread:
//! thread A mengambil `l1` lalu `l2`, thread B mengambil `l2` lalu `l1` →
//! deadlock klasik. Aturan: tetapkan urutan lock global, atau hindari memegang
//! dua lock.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    // --- Mutex: satu penulis pada satu waktu ---
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                // Guard hanya hidup selama statement ini.
                *counter.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().expect("thread gagal");
    }
    println!("counter      : {}", *counter.lock().unwrap());

    // --- RwLock: banyak pembaca, satu penulis ---
    let data = Arc::new(RwLock::new(vec![1, 2, 3]));

    let pembaca = {
        let data = Arc::clone(&data);
        thread::spawn(move || {
            // read() memberi &Vec; banyak pembaca boleh bersamaan.

            data.read().unwrap().clone()
        })
    };

    let pembaca2 = {
        let data = Arc::clone(&data);
        thread::spawn(move || data.read().unwrap().clone())
    };

    println!("pembaca 1    : {:?}", pembaca.join().unwrap());
    println!("pembaca 2    : {:?}", pembaca2.join().unwrap());

    // Penulis: butuh akses eksklusif.
    data.write().unwrap().push(4);
    println!("setelah tulis: {:?}", data.read().unwrap());

    // --- Contoh cache dengan RwLock<HashMap> ---
    let cache: Arc<RwLock<HashMap<&str, u64>>> = Arc::new(RwLock::new(HashMap::new()));
    cache.write().unwrap().insert("a", 1);
    println!("cache        : {:?}", cache.read().unwrap().get("a"));
}
