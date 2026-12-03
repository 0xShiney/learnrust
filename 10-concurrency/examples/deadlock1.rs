//! # Lesson 10.06 — Deadlock dan cara menghindarinya
//!
//! **Difficulty:** Lanjutan · **Fase:** 10-concurrency
//! **Konsep:** circular wait, lock ordering, `try_lock`, timeout, granularitas
//! **Prasyarat:** `shared_state1`
//! **Jalankan:** `cargo run --example deadlock1`
//! **Hasil belajar:** kamu bisa mengenali pola deadlock dan menulis kode yang
//! tidak bisa mengalaminya.
//!
//! ## Penjelasan
//!
//! Deadlock terjadi ketika dua thread saling menunggu resource yang dipegang
//! yang lain. Syarat klasiknya: mutual exclusion, hold-and-wait, no preemption,
//! dan **circular wait**. Memutus salah satu syarat cukup untuk mencegahnya.
//!
//! Contoh pola berbahaya:
//!
//! ```text
//! thread A: lock(l1) ... lock(l2)
//! thread B: lock(l2) ... lock(l1)   // deadlock bila berjalan bersamaan
//! ```
//!
//! Strategi pencegahan, dari yang paling sederhana:
//!
//! 1. **Urutan lock global**: selalu ambil `l1` sebelum `l2`. Semua thread
//!    mematuhi aturan yang sama.
//! 2. **Satu lock saja**: gabungkan data ke satu `Mutex<Struct>`.
//! 3. **Jangan menahan guard saat menunggu**: lepaskan lock sebelum `join()`,
//!    I/O, atau `sleep`.
//! 4. **`try_lock`**: gagal cepat, ulangi nanti (menghindari menunggu selamanya).
//! 5. **Timeout**: `parking_lot::Mutex::try_lock_for` (crate eksternal).
//!
//! Contoh ini **tidak** melakukan deadlock: ia hanya mendemonstrasikan versi
//! aman (urutan lock konsisten) dan versi `try_lock`. Jangan mengubahnya menjadi
//! deadlock nyata kecuali kamu siap menghentikan proses secara manual.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! [A] ambil l1
//! [A] ambil l1
//! [A] ambil l2 -> total 30
//! [B] ambil l2 -> total 23
//! try_lock gagal : true (tidak menunggu)
//! hasil akhir    : [10, 20, 3]
//! ```
//!
//! Urutan antarthread bisa berbeda.
//!
//! ## Eksperimen
//!
//! 1. Buat salinan file ini, tukar urutan lock pada thread B (`l2` lalu `l1`),
//!    jalankan beberapa kali. Kemungkinan besar program menggantung — hentikan
//!    dengan `Ctrl+C`. Itu deadlock nyata.
//! 2. Ganti `try_lock()` dengan `lock()` pada contoh `try_lock`. Program bisa
//!    menggantung karena menunggu lock yang dipegang thread lain.
//! 3. Tambahkan `thread::sleep` di antara dua lock pada thread A dan amati
//!    bahwa versi yang benar (urutan sama) tetap aman.
//!
//! ## Latihan
//!
//! Buat dua rekening bank sebagai `Arc<Mutex<i64>>`. Implementasikan
//! `transfer(dari, ke, jumlah)` untuk **empat** thread sekaligus tanpa deadlock
//! dan tanpa saldo negatif. Petunjuk: urutkan lock berdasarkan alamat
//! (`Arc::as_ptr`) atau id rekening.
//!
//! ## Kesalahan umum
//!
//! Menahan `MutexGuard` sambil memanggil fungsi yang juga mengambil lock yang
//! sama (deadlock rekursif). `std::sync::Mutex` tidak bersifat reentrant. Solusi:
//! lepaskan guard sebelum memanggil fungsi tersebut, atau rancang ulang agar lock
//! hanya diambil di satu lapisan.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // Dua resource dengan aturan urutan: l1 SELALU sebelum l2.
    let l1 = Arc::new(Mutex::new(10));
    let l2 = Arc::new(Mutex::new(20));

    let a = {
        let (l1, l2) = (Arc::clone(&l1), Arc::clone(&l2));
        thread::spawn(move || {
            println!("[A] ambil l1");
            let a = l1.lock().unwrap();
            // Tidur meniru pekerjaan; guard `a` masih dipegang.
            thread::sleep(Duration::from_millis(20));
            println!("[A] ambil l2");
            let b = l2.lock().unwrap();
            // total = isi l1 + isi l2

            *a + *b
        })
    };

    let b = {
        let (l1, l2) = (Arc::clone(&l1), Arc::clone(&l2));
        thread::spawn(move || {
            // Urutan yang SAMA dengan thread A: l1 lalu l2.
            println!("[B] ambil l1");
            let a = l1.lock().unwrap();
            println!("[B] ambil l2");
            let b = l2.lock().unwrap();
            // Kurangi 7 untuk membedakan hasil dari thread A.
            *a + *b - 7
        })
    };

    println!("[A] ambil l2 -> total {}", a.join().unwrap());
    println!("[B] ambil l2 -> total {}", b.join().unwrap());

    // try_lock: gagal cepat daripada menunggu.
    let data = Arc::new(Mutex::new(vec![1, 2]));
    let guard = data.lock().unwrap();
    let gagal = data.try_lock().is_err();
    println!("try_lock gagal : {gagal} (tidak menunggu)");
    drop(guard);

    // Setelah guard dilepas, lock bisa diambil lagi.
    data.lock().unwrap().push(3);
    println!("hasil akhir    : {:?}", data.lock().unwrap());
}
