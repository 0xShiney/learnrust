//! # Lesson 15.07 — Mengukur performa sebelum optimasi
//!
//! **Difficulty:** Lanjutan · **Fase:** 15-advanced-rust
//! **Konsep:** pengukuran, `std::hint::black_box`, alokasi, iterator vs loop
//! **Prasyarat:** fase 03 (iterator), `unsafe1`
//! **Jalankan:** `cargo run --release --example perf1`
//! **Hasil belajar:** kamu bisa mengukur perubahan performa sendiri, dan tahu
//! kenapa "terasa lebih cepat" bukan bukti.
//!
//! ## Penjelasan
//!
//! Aturan pertama optimasi: **ukur**. Tanpa angka, kamu hanya menebak. Aturan
//! kedua: optimalkan yang **terukur** lambat (bottleneck), bukan yang terlihat
//! rumit.
//!
//! Contoh ini membandingkan tiga hal yang sering jadi mitos:
//!
//! 1. **Release vs debug**: selisihnya bisa 10-100x. Selalu ukur dengan
//!    `--release`.
//! 2. **Iterator vs loop indeks**: umumnya setara (iterator sering bahkan lebih
//!    cepat karena menghindari bounds check), membuktikan "zero-cost abstraction".
//! 3. **Alokasi**: `String` yang di-`push` berulang tanpa `with_capacity` memicu
//!    realloc berkali-kali.
//!
//! `black_box` mencegah compiler mengoptimasi seluruh perhitungan menjadi
//! konstanta, sehingga pengukuran bermakna.
//!
//! Untuk benchmark serius, gunakan crate `criterion` (di luar dependency repo ini
//! agar `cargo build` tetap ringan). `cargo build --timings` membantu melihat
//! waktu kompilasi per crate, bukan runtime.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! mode         : debug  (angka tidak mewakili performa nyata)
//! loop indeks  : <angka> µs untuk 5.000.000 iterasi
//! iterator     : <angka> µs untuk 5.000.000 iterasi
//! tanpa kapasitas: <angka> µs
//! dengan kapasitas: <angka> µs
//! selesai (angka bervariasi antar mesin)
//! ```
//!
//! Di mode debug, `mode` bernilai `debug`; dengan `--release` bernilai `release`.
//!
//! ## Eksperimen
//!
//! 1. Jalankan tanpa `--release`, lalu dengan. Bandingkan angka (biasanya debug
//!    5-20x lebih lambat).
//! 2. Ganti `with_capacity(10_000)` menjadi `Vec::new()` dan lihat selisih waktu
//!    alokasi.
//! 3. Hapus `black_box` pada salah satu fungsi dan amati: compiler bisa
//!    menghapus seluruh loop sehingga hasilnya mendekati 0 µs.
//!
//! ## Latihan
//!
//! Ukur tiga cara menggabungkan string: `format!` di dalam loop, `push_str` ke
//! `String::with_capacity`, dan `iter().collect::<String>()`. Laporkan angkanya
//! dan jelaskan mana yang kamu pilih beserta alasannya.
//!
//! ## Kesalahan umum
//!
//! Mengukur satu kali lalu menyimpulkan. Timer sistem punya noise; jalankan
//! beberapa kali dan bandingkan median, atau gunakan `criterion` yang menangani
//! pemanasan (warm-up) dan outlier. Kesalahan kedua: mengukur kode yang
//! dioptimasi pergi oleh compiler, sehingga hasilnya 0 µs dan menyesatkan.

use std::hint::black_box;
use std::time::Instant;

const N: usize = 5_000_000;

/// Penjumlahan dengan loop berindeks (bounds check tiap akses).
/// Loop indeks dipertahankan **sengaja** supaya bisa dibandingkan dengan versi
/// iterator; clippy menyarankan iterator, dan itulah inti eksperimennya.
#[allow(clippy::needless_range_loop)]
fn via_indeks(data: &[u64]) -> u64 {
    let mut total = 0;
    for i in 0..data.len() {
        total += data[i];
    }
    total
}

/// Penjumlahan dengan iterator (bebas bounds check lewat optimasi).
fn via_iterator(data: &[u64]) -> u64 {
    data.iter().sum()
}

/// Membangun string tanpa kapasitas awal (realloc berulang).
fn tanpa_kapasitas(n: usize) -> usize {
    let mut s = String::new();
    for _ in 0..n {
        s.push('x');
    }
    s.len()
}

/// Membangun string dengan kapasitas awal (satu alokasi).
fn dengan_kapasitas(n: usize) -> usize {
    let mut s = String::with_capacity(n);
    for _ in 0..n {
        s.push('x');
    }
    s.len()
}

fn main() {
    // cfg!(debug_assertions) true berarti dibangun tanpa optimasi.
    let mode = if cfg!(debug_assertions) {
        "debug  (angka tidak mewakili performa nyata)"
    } else {
        "release"
    };
    println!("mode         : {mode}");

    let data: Vec<u64> = (0..N as u64).collect();

    let mulai = Instant::now();
    let a = via_indeks(black_box(&data));
    let waktu_indeks = mulai.elapsed();

    let mulai = Instant::now();
    let b = via_iterator(black_box(&data));
    let waktu_iter = mulai.elapsed();

    // Pastikan hasilnya dipakai, agar tidak dioptimasi pergi.
    assert_eq!(black_box(a), black_box(b));

    println!(
        "loop indeks  : {} µs untuk {N} iterasi",
        waktu_indeks.as_micros()
    );
    println!(
        "iterator     : {} µs untuk {N} iterasi",
        waktu_iter.as_micros()
    );

    let n = 100_000;
    let mulai = Instant::now();
    let panjang1 = tanpa_kapasitas(black_box(n));
    let waktu_tanpa = mulai.elapsed();

    let mulai = Instant::now();
    let panjang2 = dengan_kapasitas(black_box(n));
    let waktu_dengan = mulai.elapsed();

    assert_eq!(panjang1, panjang2);
    println!("tanpa kapasitas: {} µs", waktu_tanpa.as_micros());
    println!("dengan kapasitas: {} µs", waktu_dengan.as_micros());
    println!("selesai (angka bervariasi antar mesin)");
}
