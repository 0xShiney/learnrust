//! # Lesson 11.05 — `tokio::spawn` dan `JoinHandle`
//!
//! **Difficulty:** Menengah · **Fase:** 11-async-and-tokio
//! **Konsep:** task, `spawn`, `JoinHandle`, `JoinError`, `'static` requirement
//! **Prasyarat:** `tokio4`
//! **Jalankan:** `cargo run --example tokio5`
//! **Hasil belajar:** kamu bisa menjalankan task di latar belakang, mengambil
//! hasilnya, dan memahami batasan `'static` + `Send`.
//!
//! ## Penjelasan
//!
//! `await` menjalankan future **sampai selesai** sebelum lanjut. `spawn` berbeda:
//! ia menyerahkan future ke runtime dan langsung mengembalikan
//! `JoinHandle<T>`; task itu berjalan bersamaan dengan kode setelahnya.
//!
//! `handle.await` mengembalikan `Result<T, JoinError>`:
//!
//! - `Ok(v)` — task selesai normal,
//! - `Err(e)` — task panic (`e.is_panic()`) atau dibatalkan (`e.is_cancelled()`).
//!
//! Syarat penting: future yang di-spawn harus `Send + 'static`. Artinya tidak
//! boleh meminjam data lokal — pakai `move` untuk memindahkan kepemilikan
//! (mis. `Arc::clone`).
//!
//! `spawn` membutuhkan runtime yang aktif; di luar runtime ia panic.
//!
//! Task ringan: ribuan task async jauh lebih murah daripada ribuan thread,
//! karena semuanya berbagi thread runtime.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! spawn 3 task, tidak menunggu
//! main langsung lanjut
//! task selesai: 20
//! task selesai: 40
//! task selesai: 60
//! total          : 120
//! waktu          : ~30 ms (bersamaan)
//! arc            : 20 (dari 10)
//! task panic     : true
//! ```
//!
//! Pesan panic dari task terakhir dicetak ke **stderr** oleh runtime, jadi bisa
//! muncul sebelum baris-baris di atas. Urutan "task selesai" mengikuti urutan
//! handle yang kita `await`, bukan urutan task benar-benar selesai.
//!
//! ## Eksperimen
//!
//! 1. Hapus `move` pada closure spawn yang memakai `id`. Error `E0521`/`E0597`:
//!    future tidak boleh meminjam variabel lokal.
//! 2. Buat satu task `panic!("boom")` dan `await` handle-nya. Kamu mendapat
//!    `JoinError` dengan `is_panic() == true`, sementara task lain tetap jalan.
//! 3. Spawn task yang `sleep(10s)`, lalu drop handle tanpa await. Task tetap
//!    jalan sampai runtime selesai (detached task).

use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn kerja(id: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    id * 20
}

#[tokio::main]
async fn main() {
    println!("spawn 3 task, tidak menunggu");
    let mulai = Instant::now();

    // `spawn` butuh `'static`: `move` memindahkan `id` dan `ms` ke task.
    let mut handles = Vec::new();
    for (id, ms) in [(1u32, 30u64), (2, 10), (3, 20)] {
        handles.push(tokio::spawn(async move { kerja(id, ms).await }));
    }

    println!("main langsung lanjut");

    let mut total = 0;
    for h in handles {
        // await pada JoinHandle menunggu task itu (urutan handle, bukan urutan selesai).
        let nilai = h.await.expect("task tidak boleh gagal");
        println!("task selesai: {nilai}");
        total += nilai;
    }
    println!("total          : {total}");
    println!(
        "waktu          : {} ms (bersamaan)",
        mulai.elapsed().as_millis()
    );

    // Data bersama antar-task: Arc (bukan Rc, karena task bisa pindah thread).
    let nilai = Arc::new(10u32);
    let n2 = Arc::clone(&nilai);
    let h = tokio::spawn(async move {
        sleep(Duration::from_millis(5)).await;
        *n2 * 2
    });
    let hasil = h.await.unwrap();
    println!("arc            : {hasil} (dari {})", *nilai);

    // Menangani task yang panic.
    let gagal = tokio::spawn(async {
        panic!("boom");
    });
    let err = gagal.await;
    println!(
        "task panic     : {}",
        err.is_err() && err.unwrap_err().is_panic()
    );
}
