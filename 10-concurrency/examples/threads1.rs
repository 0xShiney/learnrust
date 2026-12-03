//! # Lesson 10.01 — Thread dasar
//!
//! **Difficulty:** Menengah · **Fase:** 10-concurrency
//! **Konsep:** `thread::spawn`, `JoinHandle`, `join`, closure `move`
//! **Prasyarat:** fase 09
//! **Jalankan:** `cargo run --example threads1`
//! **Hasil belajar:** kamu bisa menjalankan pekerjaan di thread terpisah dan
//! mengambil hasilnya, serta mengetahui apa yang terjadi bila satu thread panic.
//!
//! ## Penjelasan
//!
//! `thread::spawn(closure)` membuat thread OS baru dan mengembalikan
//! `JoinHandle<T>`; `T` adalah tipe nilai yang dikembalikan closure.
//!
//! `handle.join()` **memblokir** thread saat ini sampai thread tersebut selesai,
//! lalu mengembalikan `Result<T, Box<dyn Any + Send>>`: `Err` bila thread panic.
//! Join penting karena dua alasan: memastikan pekerjaan selesai, dan meneruskan
//! panic ke thread utama.
//!
//! Closure harus `move` ketika membawa data yang tidak dipinjam (mis. `String`),
//! karena borrow checker tidak bisa menjamin data itu hidup selama thread baru.
//! `move` memindahkan kepemilikan ke closure.
//!
//! Thread yang tidak pernah di-join tetap berjalan; bila `main` selesai, seluruh
//! proses berakhir dan thread lain dihentikan begitu saja.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! thread 1 selesai: 10
//! thread 2 selesai: 20
//! thread 3 selesai: 30
//! total: 60
//! thread panic tertangkap: true
//! core tersedia: <jumlah core mesin, mis. 8>
//! ```
//!
//! Urutan baris "thread N selesai" **tidak deterministik**.
//!
//! ## Eksperimen
//!
//! 1. Hapus `move` pada closure yang memakai `nama`. Error `E0373` menjelaskan
//!    closure mungkin hidup lebih lama dari variabel yang dipinjam.
//! 2. Tambahkan `panic!("boom")` di dalam satu thread dan `join().unwrap()`
//!    pada handle-nya. Program utama panic dengan pesan "boom" — itulah cara
//!    panic diteruskan.
//! 3. Ganti `join()` dengan `join().unwrap_or(0)` dan lihat program tetap
//!    berjalan meski satu thread gagal.
//!
//! ## Latihan
//!
//! Spawn 4 thread yang masing-masing menghitung `fib(n)` untuk `n` berbeda,
//! kumpulkan hasilnya dalam urutan yang benar (bukan urutan selesai), lalu cetak.
//!
//! ## Kesalahan umum
//!
//! Menjalankan 100.000 thread karena "lebih banyak lebih cepat". Setiap thread OS
//! memakan stack (~2 MB default) dan biaya context switch. Untuk banyak tugas
//! kecil, gunakan `chunks` + jumlah thread sebanyak core, atau async task (fase
//! 11) yang jauh lebih murah.

use std::thread;
use std::time::Duration;

fn main() {
    let mut handles = Vec::new();

    for i in 1..=3 {
        // `move` memindahkan `i` (Copy) ke dalam closure.
        let handle = thread::spawn(move || {
            // Tidur meniru pekerjaan I/O; urutan selesai jadi tidak deterministik.
            thread::sleep(Duration::from_millis(10 * (4 - i)));
            i * 10
        });
        handles.push(handle);
    }

    let mut total = 0;
    for h in handles {
        // join() mengembalikan Result; kita asumsikan tidak ada panic di sini.
        let nilai = h.join().expect("thread gagal");
        println!("thread {} selesai: {nilai}", nilai / 10);
        total += nilai;
    }
    println!("total: {total}");

    // Menangani panic dari thread lain.
    let gagal = thread::spawn(|| -> i32 {
        panic!("boom");
    });
    let hasil = gagal.join();
    println!("thread panic tertangkap: {}", hasil.is_err());

    // Berapa banyak tugas CPU yang bisa berjalan paralel di mesin ini.
    let core = thread::available_parallelism().map_or(1, |n| n.get());
    println!("core tersedia: {core}");

    // Thread yang di-join memastikan semua pekerjaan selesai sebelum main keluar.
}
