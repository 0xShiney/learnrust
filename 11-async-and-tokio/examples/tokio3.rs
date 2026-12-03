//! # Lesson 11.03 — Future sebagai nilai
//!
//! **Difficulty:** Menengah · **Fase:** 11-async-and-tokio
//! **Konsep:** `impl Future`, `Pin<Box<dyn Future>>`, menyimpan future di koleksi
//! **Prasyarat:** `tokio2`
//! **Jalankan:** `cargo run --example tokio3`
//! **Hasil belajar:** kamu bisa memperlakukan future seperti nilai biasa:
//! menyimpannya, memasukkan ke `Vec`, dan menjalankannya nanti dalam urutan
//! pilihanmu.
//!
//! ## Penjelasan
//!
//! Karena future adalah nilai, ia bisa disimpan. Tapi setiap `async fn` atau
//! `async {}` menghasilkan **tipe unik yang berbeda** — walau hasilnya sama.
//! Karena itu `Vec<impl Future>` tidak mungkin; kamu memerlukan trait object:
//!
//! ```text
//! let futures: Vec<Pin<Box<dyn Future<Output = u32>>>> =
//!     vec![Box::pin(kerja(1)), Box::pin(kerja(2))];
//! ```
//!
//! Kenapa `Pin<Box<...>>`? Fungsi async dikompilasi menjadi state machine yang
//! **tidak boleh dipindah** setelah di-poll (ia bisa menyimpan referensi ke
//! dirinya sendiri). `Pin` memberi jaminan itu. `Box::pin(x)` memindahkan `x` ke
//! heap lalu mem-pin-nya.
//!
//! Membedakan **membuat** future dan **menjalankannya** adalah kunci memahami
//! async Rust: membuat tidak melakukan apa pun, menjalankan (`await`) berarti
//! polling sampai selesai.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! dibuat 3 future, belum ada yang berjalan
//! hasil 1: 10
//! hasil 2: 20
//! hasil 3: 30
//! jumlah : 60
//! waktu  : <angka> ms (sekuensial)
//! blok   : dari async block
//! ```
//!
//! ## Eksperimen
//!
//! 1. Jalankan `futures` dalam urutan terbalik dengan `pop()`. Perhatikan
//!    bahwa total waktunya sama, hanya urutannya berubah — bukti future tidak
//!    menyimpan "waktu mulai" sampai di-poll.
//! 2. Ganti `Vec<Pin<Box<dyn Future>>>` dengan `Vec<impl Future>` dan baca error
//!    `E0308` yang menjelaskan setiap async block punya tipe berbeda.
//! 3. Simpan future di `Option` lalu `.take()` dan await saat dibutuhkan (pola
//!    lazy initialization).
//!
//! ## Latihan
//!
//! Buat `Vec<Pin<Box<dyn Future<Output = String>>>>` berisi tiga pekerjaan
//! berbeda (membaca "file", "network", "cache" tiruan dengan `sleep` berbeda),
//! lalu jalankan **satu per satu** sambil mengukur waktu masing-masing.
//!
//! ## Kesalahan umum
//!
//! Mengira `Box::pin` itu "optimasi". Ia mekanisme keamanan untuk self-reference,
//! dan menambah alokasi heap. Pakai hanya ketika tipe future perlu diseragamkan
//! atau dikembalikan dari trait method.

use std::future::Future;
use std::pin::Pin;
use std::time::{Duration, Instant};
use tokio::time::sleep;

/// Setiap panggilan `kerja` tetap fungsi yang sama, tapi async fn generik
/// kehidupannya berbeda per argumen -> gunakan `dyn Future` untuk koleksi.
async fn kerja(id: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    id * 10
}

#[tokio::main]
async fn main() {
    // Membuat future TIDAK menjalankannya.
    let futures: Vec<Pin<Box<dyn Future<Output = u32>>>> = vec![
        Box::pin(kerja(1, 20)),
        Box::pin(kerja(2, 10)),
        Box::pin(kerja(3, 5)),
    ];
    println!("dibuat {} future, belum ada yang berjalan", futures.len());

    let mulai = Instant::now();
    let mut jumlah = 0;
    // Sekarang kita jalankan satu per satu (masih sekuensial).
    for (i, f) in futures.into_iter().enumerate() {
        let nilai = f.await;
        println!("hasil {}: {nilai}", i + 1);
        jumlah += nilai;
    }
    println!("jumlah : {jumlah}");
    println!("waktu  : {} ms (sekuensial)", mulai.elapsed().as_millis());

    // Future juga bisa dibuat dari async block.
    let blok = async {
        sleep(Duration::from_millis(1)).await;
        String::from("dari async block")
    };
    println!("blok   : {}", blok.await);
}
