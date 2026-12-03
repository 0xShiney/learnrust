//! # Lesson 08.03 — Test async
//!
//! **Difficulty:** Lanjutan · **Fase:** 08-testing-and-debugging
//! **Konsep:** `#[tokio::test]`, `flavor`, timeout pada test, test konkurensi
//! **Prasyarat:** `tests2` (dan `11-async-and-tokio` untuk pemahaman async)
//! **Jalankan:** `cargo test --example tests3`
//! **Hasil belajar:** kamu bisa menguji fungsi `async fn` tanpa menebak-nebak,
//! termasuk test yang memverifikasi dua operasi berjalan bersamaan.
//!
//! ## Penjelasan
//!
//! Fungsi `async fn` tidak bisa dipanggil dari `#[test]` biasa karena tidak ada
//! runtime yang menjalankan future-nya. `#[tokio::test]` membuat runtime kecil
//! (single-threaded secara default) untuk satu test:
//!
//! ```text
//! #[tokio::test]
//! async fn test_saya() {
//!     assert_eq!(async_fn(1).await, 1);
//! }
//! ```
//!
//! `#[tokio::test(flavor = "multi_thread", worker_threads = 2)]` memakai runtime
//! multi-thread, dan `#[tokio::test(start_paused = true)]` memakai waktu
//! virtual: `tokio::time::sleep` langsung "melompat" sehingga test timeout
//! berjalan instan. Fitur `start_paused` membutuhkan `tokio` dengan feature
//! `test-util`; repo ini memakai `features = ["full"]` sehingga tersedia.
//!
//! Untuk memverifikasi konkurensi, ukur waktu: dua `sleep(50ms)` berurutan makan
//! ~100ms, sedangkan `join!` makan ~50ms.
//!
//! ## Output yang diharapkan
//!
//! `cargo test --example tests3`:
//!
//! ```text
//! running 3 tests
//! test tests::hitung_async ... ok
//! test tests::konkuren_lebih_cepat ... ok
//! test tests::waktu_virtual ... ok
//! ```
//!
//! Durasi total ketiga test biasanya < 150 ms karena `start_paused` memakai waktu
//! virtual. Angka persisnya bervariasi.
//!
//! ## Eksperimen
//!
//! 1. Ubah `join!` menjadi panggilan berurutan (`.await` satu per satu) pada
//!    `konkuren_lebih_cepat`. Test gagal karena durasinya ~2x lebih lama — bukti
//!    nyata perbedaan sequential vs concurrent.
//! 2. Hapus `start_paused = true` dan lihat durasi test nyata (100 ms) di output.
//! 3. Tambahkan `tokio::time::timeout` di dalam test dan pastikan future yang
//!    terlalu lama menghasilkan `Err(Elapsed)`.
//!
//! ## Latihan
//!
//! Buat `async fn jumlahkan(v: Vec<u32>) -> u32` yang menjalankan beberapa
//! "pekerjaan" async secara paralel dengan `tokio::join!`, lalu tulis test yang
//! memastikan hasilnya benar dan waktunya lebih cepat daripada versi berurutan.
//!
//! ## Kesalahan umum
//!
//! Memakai `#[test]` pada `async fn`. Error:
//! `error[E0728]: 'await' is only allowed inside async functions` atau
//! `future cannot be sent between threads safely`. Solusi: `#[tokio::test]`.
//! Kesalahan kedua: memakai `std::thread::sleep` di dalam test async — itu
//! memblokir runtime. Gunakan `tokio::time::sleep`.

// `Duration` dan `lambat` hanya dipakai oleh test di bawah, jadi dibatasi
// dengan `cfg(test)` agar build tanpa test tidak menghasilkan dead code.
#[cfg(test)]
use std::time::Duration;

/// Kerja async tiruan: menunggu lalu mengembalikan nilai.
#[cfg(test)]
async fn lambat(nilai: u32, ms: u64) -> u32 {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    nilai * 2
}

fn main() {
    println!("jalankan `cargo test --example tests3` untuk 3 test async");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hitung_async() {
        assert_eq!(lambat(5, 1).await, 10);
    }

    #[tokio::test(start_paused = true)]
    async fn konkuren_lebih_cepat() {
        // `tokio::time::Instant` mengikuti jam virtual; `std::time::Instant` tidak.
        let mulai = tokio::time::Instant::now();
        // join! menjalankan keduanya bersamaan pada runtime yang sama.
        let (a, b) = tokio::join!(lambat(1, 50), lambat(2, 50));
        let durasi = mulai.elapsed();

        assert_eq!((a, b), (2, 4));
        // Dengan waktu virtual, durasi "terlihat" ~50ms, bukan ~100ms.
        assert!(
            durasi < Duration::from_millis(100),
            "join! seharusnya tidak menjumlahkan durasi: {durasi:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn waktu_virtual() {
        let mulai = tokio::time::Instant::now();
        // Sleep 10 detik tetapi tidak benar-benar menunggu 10 detik.
        tokio::time::sleep(Duration::from_secs(10)).await;
        assert!(mulai.elapsed() >= Duration::from_secs(10));
    }
}
