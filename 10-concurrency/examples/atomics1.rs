//! # Lesson 10.04 — Atomic types
//!
//! **Difficulty:** Lanjutan · **Fase:** 10-concurrency
//! **Konsep:** `AtomicUsize`, `fetch_add`, `compare_exchange`, `Ordering`
//! **Prasyarat:** `shared_state1`
//! **Jalankan:** `cargo run --example atomics1`
//! **Hasil belajar:** kamu bisa memakai counter lock-free dan tahu kapan
//! `Ordering::SeqCst` berlebihan.
//!
//! ## Penjelasan
//!
//! Atomic adalah operasi yang tidak bisa terbelah: membaca-menambah-menulis
//! terjadi sebagai satu langkah, sehingga tidak ada data race. Ia jauh lebih
//! murah daripada `Mutex` untuk operasi tunggal seperti counter.
//!
//! Operasi umum: `load`, `store`, `fetch_add`, `fetch_sub`, `swap`,
//! `compare_exchange`, `fetch_update`.
//!
//! **Memory ordering** mengatur seberapa ketat compiler/CPU boleh menyusun ulang
//! akses memori:
//!
//! | Ordering | Biaya | Kapan |
//! | --- | --- | --- |
//! | `Relaxed` | termurah | counter statistik, tidak ada sinkronisasi data lain |
//! | `Acquire`/`Release` | sedang | publikasi data lewat flag (pola umum) |
//! | `SeqCst` | termahal | default aman, urutan total konsisten |
//!
//! Untuk pemula dan sebagian besar kode aplikasi: pakai `SeqCst`. Optimasi
//! ordering hanya setelah mengukur dan benar-benar memahami model memori.
//!
//! `AtomicUsize` **tidak** menggantikan `Mutex<Vec<T>>`: atomics hanya untuk
//! nilai kecil yang muat di satu register.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! counter relaxed : 4000
//! flag diset     : true
//! nilai saat cas : 5
//! nilai akhir    : 6
//! statistik      : 3 request
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `Ordering::Relaxed` dengan `SeqCst` pada counter. Hasilnya sama;
//!    perbedaannya baru terasa pada pola publikasi data yang kompleks.
//! 2. Bandingkan waktu 4 thread × 1.000.000 `fetch_add` dengan versi
//!    `Mutex<usize>` memakai `Instant`. Perbedaannya biasanya signifikan.
//! 3. Ubah `compare_exchange` agar berhasil (bandingkan dengan nilai yang benar)
//!    dan amati cabang `Ok`.
//!
//! ## Latihan
//!
//! Buat `struct Stats { request: AtomicUsize, error: AtomicUsize }` dengan method
//! `catat_ok(&self)` dan `catat_error(&self)` (keduanya `&self`), dipakai oleh
//! 4 thread, lalu cetak rasionya.
//!
//! ## Kesalahan umum
//!
//! Menganggap atomic memberi "sinkronisasi otomatis" untuk banyak variabel.
//! Atomic menjamin operasi tunggal; untuk menjaga konsistensi beberapa nilai
//! sekaligus, kamu tetap butuh lock. Contoh: memindahkan saldo dari akun A ke B
//! bukan satu operasi atomic, jadi `Mutex` lebih tepat.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

fn main() {
    // Arc<AtomicUsize>: shared + update lock-free.
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();

    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                // fetch_add mengembalikan nilai SEBELUM penambahan.
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for h in handles {
        h.join().expect("thread gagal");
    }
    println!("counter relaxed : {}", counter.load(Ordering::Relaxed));

    // AtomicBool sebagai flag.
    let flag = AtomicBool::new(false);
    flag.store(true, Ordering::Release);
    println!("flag diset     : {}", flag.load(Ordering::Acquire));

    // compare_exchange: ubah hanya bila nilai saat ini sama dengan harapan.
    let nilai = AtomicUsize::new(5);
    match nilai.compare_exchange(5, 6, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(lama) => println!("nilai saat cas : {lama}"),
        Err(sekarang) => println!("gagal, nilai   : {sekarang}"),
    }
    println!("nilai akhir    : {}", nilai.load(Ordering::SeqCst));

    // Pola "update bersyarat": CAS berulang sampai berhasil. Ini yang dilakukan
    // `fetch_update`/`try_update` di dalam (keduanya butuh Rust lebih baru).
    let statistik = AtomicUsize::new(0);
    for _ in 0..3 {
        let mut sekarang = statistik.load(Ordering::SeqCst);
        loop {
            match statistik.compare_exchange_weak(
                sekarang,
                sekarang + 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => break,
                Err(terbaru) => sekarang = terbaru, // ada thread lain; ulangi
            }
        }
    }
    println!(
        "statistik      : {} request",
        statistik.load(Ordering::SeqCst)
    );
}
