//! # Lesson 09.07 — `Arc<Mutex<T>>`
//!
//! **Difficulty:** Lanjutan · **Fase:** 09-memory-and-smart-pointers
//! **Konsep:** shared ownership antar-thread, mutual exclusion, `lock`, deadlock
//! **Prasyarat:** `rc1`, `refcell1`
//! **Jalankan:** `cargo run --example mutex_arc1`
//! **Hasil belajar:** kamu bisa membagi state mutable antar-thread tanpa data
//! race, dan tahu kapan lock harus dilepas.
//!
//! ## Penjelasan
//!
//! `Arc<T>` = `Rc<T>` yang aman antar-thread (atomik). `Mutex<T>` memberi akses
//! eksklusif: hanya satu thread yang boleh memegang data pada satu waktu.
//!
//! ```text
//! let data = Arc::new(Mutex::new(0));
//! let d2 = Arc::clone(&data);
//! thread::spawn(move || { *d2.lock().unwrap() += 1; });
//! ```
//!
//! `lock()` mengembalikan `LockResult<MutexGuard<T>>`. Guard adalah RAII: lock
//! **otomatis dilepas** saat guard di-drop (akhir scope). Ini mencegah lupa
//! `unlock`.
//!
//! `unwrap()` pada `lock()` menangani kasus *poisoning*: bila thread pemegang
//! lock panic, lock ditandai rusak. Di kode produksi, pikirkan apakah data masih
//! bisa dipercaya (`into_inner()`) atau harus dianggap gagal.
//!
//! **Deadlock** terjadi bila dua thread saling menunggu lock. Pencegahannya:
//! selalu ambil lock dalam urutan yang sama, dan jangan menahan dua lock bila
//! bisa dihindari. `try_lock()` bisa dipakai untuk menghindari blocking.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! counter akhir : 4000
//! log           : 4 entri
//! urut          : [0, 1, 2, 3]
//! ```
//!
//! Jumlah akhir harus **selalu** 4000 (4 thread × 1000), meskipun urutan
//! penambahan tidak deterministik.
//!
//! ## Eksperimen
//!
//! 1. Ganti `Arc<Mutex<i32>>` dengan `Arc<i32>` dan coba `+= 1` di dalam thread.
//!    Compiler menolak: `cannot assign to data in an 'Arc'`.
//! 2. Simpan `let guard = data.lock().unwrap();` di awal lalu lakukan loop panjang
//!    di dalam scope-nya. Amati bahwa thread lain menunggu — itu efek lock
//!    yang ditahan terlalu lama.
//! 3. Ganti `lock().unwrap()` menjadi `lock().expect("poison")` lalu panic di
//!    salah satu thread; lihat pesan poison di thread lain.
//!
//! ## Latihan
//!
//! Buat `Arc<Mutex<Vec<usize>>>` yang dipakai 4 thread untuk mencatat id thread
//! masing-masing 5 kali. Setelah semua join, urutkan dan pastikan ada 20 entri.
//!
//! ## Kesalahan umum
//!
//! Menahan guard sambil menunggu thread lain yang butuh lock yang sama → deadlock
//! (program berhenti tanpa error). Tanda-tandanya: program menggantung, CPU
//! rendah. Solusi: persempit scope guard, atau ubah desain agar thread tidak
//! saling menunggu.

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // State yang dibagi: satu counter, satu log.
    let counter = Arc::new(Mutex::new(0));
    let log = Arc::new(Mutex::new(Vec::new()));

    let mut handles = Vec::new();

    for id in 0..4 {
        // `Arc::clone` hanya menambah hitungan referensi; data tetap satu.
        let counter = Arc::clone(&counter);
        let log_arc = Arc::clone(&log);

        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                // Guard hidup hanya untuk satu statement ini.
                *counter.lock().unwrap() += 1;
            }
            // Lock log terpisah, diambil setelah lock counter dilepas.
            log_arc.lock().unwrap().push(id);
        }));
    }

    // Join semua thread: tunggu selesai dan teruskan panic bila ada.
    for h in handles {
        h.join().expect("thread gagal");
    }

    let total = *counter.lock().unwrap();
    let mut entri = log.lock().unwrap().clone();
    entri.sort_unstable();

    println!("counter akhir : {total}");
    println!("log           : {} entri", entri.len());
    println!("urut          : {entri:?}");
}
