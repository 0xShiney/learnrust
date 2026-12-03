//! # Lesson 11.04 — Runtime dan `#[tokio::main]`
//!
//! **Difficulty:** Menengah · **Fase:** 11-async-and-tokio
//! **Konsep:** executor, reactor, `current_thread` vs `multi_thread`, `Builder`
//! **Prasyarat:** `tokio3`
//! **Jalankan:** `cargo run --example tokio4`
//! **Hasil belajar:** kamu bisa menjelaskan apa yang dilakukan runtime, dan
//! membangun runtime secara manual dengan konfigurasi berbeda.
//!
//! ## Apa yang dilakukan runtime
//!
//! Tokio punya dua bagian:
//!
//! - **Executor**: menyimpan task yang siap dan mem-poll future-nya. Ketika
//!   future mengembalikan `Pending`, executor menyimpannya sampai ada yang
//!   membangunkan (wake) task itu.
//! - **Reactor/driver I/O**: memberi tahu executor ketika socket/timer siap
//!   (memakai epoll/kqueue/IOCP).
//!
//! `#[tokio::main]` hanyalah makro yang membungkus `main` menjadi:
//!
//! ```text
//! fn main() {
//!     tokio::runtime::Builder::new_multi_thread()
//!         .enable_all()
//!         .build().unwrap()
//!         .block_on(async { ...isi main kamu... })
//! }
//! ```
//!
//! Dua flavor:
//!
//! | Flavor | Thread | Cocok untuk |
//! | --- | --- | --- |
//! | `current_thread` | 1 | test, CLI sederhana, `!Send` futures |
//! | `multi_thread` (default) | banyak worker | server dengan beban I/O |
//!
//! `current_thread` **bukan** berarti "tidak concurrent": banyak task tetap
//! berjalan bergantian di satu thread. Yang hilang adalah paralelisme CPU.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! flavour      : manual multi_thread (2 worker)
//! hasil        : a selesai dan b selesai
//! waktu        : ~20 ms
//! single thread: x selesai dan y selesai
//! jumlah worker: 1
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `worker_threads(2)` menjadi 1. Hasilnya tetap sama untuk tugas I/O;
//!    perbedaannya terasa pada kerja CPU (coba `spawn_blocking` di tokio11).
//! 2. Ganti `.block_on` dengan memanggil `runtime.block_on` dua kali setelah
//!    runtime dibuat; setelah `Runtime::drop`, memanggil `block_on` lagi akan
//!    panic — runtime sudah ditutup.
//! 3. Buat runtime `current_thread` lalu spawn task yang `sleep`. Keduanya
//!    selesai karena executor bergantian, bukan paralel.
//!
//! ## Latihan
//!
//! Buat fungsi yang menerima jumlah worker dan mengembalikan `Runtime`. Pakai
//! runtime itu untuk menjalankan `3` task `sleep(20ms)` dan ukur durasinya dengan
//! 1 worker vs 4 worker.
//!
//! ## Kesalahan umum
//!
//! Membuat runtime baru di dalam async code (runtime di dalam runtime). Hasilnya
//! panic: `Cannot start a runtime from within a runtime`. Runtime dibuat **sekali**
//! di `main` (atau lewat `#[tokio::main]`), lalu diteruskan lewat `.await`.

use std::time::Instant;
use tokio::runtime::Builder;
use tokio::time::{Duration, sleep};

async fn tugas(nama: &str) -> String {
    sleep(Duration::from_millis(20)).await;
    format!("{nama} selesai")
}

fn main() {
    // 1. Runtime yang dikonfigurasi manual.
    let rt = Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .thread_name("lab-worker")
        .build()
        .expect("gagal membuat runtime");

    println!("flavour      : manual multi_thread (2 worker)");

    rt.block_on(async {
        let mulai = Instant::now();
        // join! menjalankan keduanya bersamaan (detail di tokio6).
        let (a, b) = tokio::join!(tugas("a"), tugas("b"));
        println!("hasil        : {a} dan {b}");
        println!("waktu        : {} ms", mulai.elapsed().as_millis());
    });

    // 2. Runtime single-thread: tetap concurrent, tanpa paralelisme CPU.
    let rt_single = Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("gagal membuat runtime single thread");

    rt_single.block_on(async {
        let (a, b) = tokio::join!(tugas("x"), tugas("y"));
        println!("single thread: {a} dan {b}");
        println!("jumlah worker: 1");
    });

    // Runtime di-drop di akhir main; semua task yang belum selesai dihentikan.
}
