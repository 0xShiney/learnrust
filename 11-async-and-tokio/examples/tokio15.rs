//! # Lesson 11.15 — Stream async dan backpressure
//!
//! **Difficulty:** Lanjutan · **Fase:** 11-async-and-tokio
//! **Konsep:** `Stream`, `then`, `filter`, `collect`, backpressure, `JoinSet`
//! **Prasyarat:** `tokio14`
//! **Jalankan:** `cargo run --example tokio15`
//! **Hasil belajar:** kamu bisa memproses urutan nilai async satu per satu, dan
//! membatasi berapa banyak pekerjaan yang berjalan bersamaan.
//!
//! ## Penjelasan
//!
//! `Future<Output = T>` = satu nilai di masa depan.
//! `Stream<Item = T>` = **banyak** nilai di masa depan (seperti `Iterator` yang
//! async).
//!
//! Adapter di `tokio_stream::StreamExt` (perhatikan: tokio-stream **bukan**
//! `futures` — himpunan adapter-nya lebih kecil):
//!
//! | Adapter | Fungsi |
//! | --- | --- |
//! | `next()` | ambil nilai berikutnya (`Option<Item>`) |
//! | `map` / `then` | ubah item (sinkron / async) |
//! | `filter` | saring item (closure async) |
//! | `take(n)` | ambil maksimal `n` item |
//! | `collect()` | kumpulkan semua item ke koleksi |
//! | `chunks(n)` / `chunks_timeout(d, n)` | kelompokkan item |
//!
//! `buffer_unordered`/`buffered` berasal dari **`futures::StreamExt`**, bukan
//! tokio-stream. Tanpa crate `futures`, cara idiomatis membatasi konkurensi di
//! Tokio adalah **`JoinSet`**: spawn maksimal `n` tugas, dan setiap kali satu
//! selesai, ambil antrean berikutnya.
//!
//! **Backpressure** muncul alami saat stream diproses dengan `.next().await`:
//! producer hanya menghasilkan item ketika diminta. Dengan `JoinSet` dan batas
//! `n`, tidak lebih dari `n` pekerjaan berjalan sekaligus — memori dan koneksi
//! tidak meledak meski antreannya 100.000 URL.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! stream    : 2
//! stream    : 4
//! stream    : 6
//! terfilter : [4, 6]
//! join set  : [10, 20, 30, 40], ~30-40 ms (batas 2 bersamaan)
//! berurutan : [10, 20, 30]
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah batas `TERSEDIA` dari 2 menjadi 4 dan bandingkan durasinya (idealnya
//!    separuh).
//! 2. Cetak urutan `hasil` pada `JoinSet`; hasil **tidak** dijamin berurutan
//!    karena bergantung siapa selesai lebih dulu.
//! 3. Tambahkan `.take(2)` sebelum `then` dan pastikan hanya dua item diproses —
//!    bukti stream bersifat lazy.
//!
//! ## Latihan
//!
//! Buat stream 10 "URL" tiruan (`sleep` acak 10-50 ms) lalu proses dengan batas
//! konkurensi 3 memakai `JoinSet`. Urutkan hasilnya berdasarkan indeks, cetak,
//! dan ukur total waktunya.
//!
//! ## Kesalahan umum
//!
//! Membuat semua future sekaligus (`Vec<Future>` lalu `join_all`) untuk 10.000
//! item. Semuanya mulai bersamaan → memori meledak dan server tujuan kewalahan.
//! Selalu tetapkan batas konkurensi yang masuk akal (mis. 10-50 untuk HTTP).
//! Kesalahan kedua: memakai `buffer_unordered` tanpa crate `futures` — method itu
//! tidak ada di `tokio_stream::StreamExt`.

use std::collections::VecDeque;
use std::time::{Duration, Instant};
use tokio::task::JoinSet;
use tokio::time::sleep;
use tokio_stream::{StreamExt, iter};

/// Pekerjaan async tiruan: 15 ms lalu hasilkan `i * 10`.
async fn kerja(i: u32) -> u32 {
    sleep(Duration::from_millis(15)).await;
    i * 10
}

/// Batas pekerjaan bersamaan untuk demo `JoinSet`.
const TERSEDIA: usize = 2;

#[tokio::main]
async fn main() {
    // 1. Stream dari iterator; setiap item diproses async dengan `then`.
    let stream = iter(1..=3).then(|i| async move {
        sleep(Duration::from_millis(5)).await;
        i * 2
    });
    // `then` menghasilkan tipe yang `!Unpin`, jadi stream harus di-pin sebelum
    // `.next()`. `tokio::pin!` mem-pin di stack (tanpa alokasi heap).
    tokio::pin!(stream);

    while let Some(v) = stream.next().await {
        println!("stream    : {v}");
    }

    // 2. Adapter lain: map + filter + collect. Di tokio-stream, `filter`
    // menerima closure sinkron yang mengembalikan bool.
    let terfilter: Vec<i32> = iter(1..=3)
        .map(|i| i * 2)
        .filter(|v| *v > 2)
        .collect()
        .await;
    println!("terfilter : {terfilter:?}");

    // 3. Batasi konkurensi dengan JoinSet: maksimal TERSEDIA tugas berjalan.
    let mulai = Instant::now();
    let mut antrean: VecDeque<u32> = (1u32..=4).collect();

    let mut set = JoinSet::new();
    for _ in 0..TERSEDIA {
        if let Some(i) = antrean.pop_front() {
            set.spawn(kerja(i));
        }
    }

    let mut hasil = Vec::new();
    while let Some(selesai) = set.join_next().await {
        match selesai {
            Ok(v) => hasil.push(v),
            Err(e) => eprintln!("tugas gagal: {e}"),
        }
        // Begitu satu slot kosong, isi dengan pekerjaan berikutnya.
        if let Some(i) = antrean.pop_front() {
            set.spawn(kerja(i));
        }
    }
    hasil.sort_unstable();

    println!(
        "join set  : {:?}, ~{} ms (batas {TERSEDIA} bersamaan)",
        hasil,
        mulai.elapsed().as_millis()
    );

    // 4. Bila urutan hasil penting dan jumlahnya kecil, `join!` lebih sederhana:
    // urutan hasil mengikuti urutan argumen, bukan urutan selesai.
    let (a, b, c) = tokio::join!(kerja(1), kerja(2), kerja(3));
    println!("berurutan : {:?}", [a, b, c]);
}
