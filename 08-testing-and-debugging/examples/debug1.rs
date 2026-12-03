//! # Lesson 08.04 — Debugging dengan `dbg!` dan `tracing`
//!
//! **Difficulty:** Menengah · **Fase:** 08-testing-and-debugging
//! **Konsep:** `dbg!`, logging terstruktur, `tracing`, level log, `RUST_LOG`
//! **Prasyarat:** `tests1`
//! **Jalankan:** `cargo run --example debug1`
//! **Dengan log debug:** `RUST_LOG=debug cargo run --example debug1`
//! **Hasil belajar:** kamu bisa memilih alat observasi yang tepat: `dbg!` untuk
//! sesi singkat, `tracing` untuk kode yang tetap dipantau di produksi.
//!
//! ## Penjelasan
//!
//! `dbg!(ekspresi)` mencetak ke **stderr**: nama file, nomor baris, ekspresi, dan
//! nilainya. Ia mengembalikan nilai aslinya, jadi bisa diselipkan ke tengah
//! ekspresi tanpa mengubah logika:
//!
//! ```text
//! let total = dbg!(harga) * 2;   // tetap mengembalikan harga
//! ```
//!
//! Habis dipakai debugging, **hapus** `dbg!` sebelum commit.
//!
//! Untuk kode yang perlu log permanen, gunakan crate `tracing` (atau `log`).
//! `tracing` mendukung field terstruktur (`user_id = 42`) dan span (rentang
//! operasi), sehingga log bisa difilter dan dianalisis mesin.
//!
//! ```text
//! tracing::info!(pesanan = 7, "pesanan diproses");
//! tracing::debug!("detail yang hanya perlu saat debugging");
//! tracing::error!(error = %e, "gagal menyimpan");
//! ```
//!
//! `tracing_subscriber` mengatur output dan filter. `RUST_LOG` menentukan level:
//! `error < warn < info < debug < trace`. Contoh `RUST_LOG=debug` menampilkan
//! semua level sampai `debug`. `RUST_LOG=debug1=debug` hanya untuk crate ini.
//!
//! ## Output yang diharapkan
//!
//! Tanpa `RUST_LOG` (default `info`):
//!
//! ```text
//! [src/.../debug1.rs:56:18] harga = 1500
//! INFO hitung: sedang menghitung total=2
//! INFO hitung: berikutnya id=1 total=1500
//! INFO hitung: berikutnya id=2 total=3000
//! INFO hitung: selesai total=3000
//! hasil = 3000
//! ```
//!
//! Baris `[src/...]` adalah keluaran `dbg!` ke stderr, sehingga urutannya bisa
//! terlihat berbeda dari `println!` tergantung buffering.
//! Format baris log bisa sedikit berbeda antar versi `tracing-subscriber`.
//!
//! ## Eksperimen
//!
//! 1. Jalankan `RUST_LOG=trace cargo run --example debug1`. Perhatikan level
//!    `debug`/`trace` belum ada di kode — tambahkan `tracing::debug!` lalu
//!    bandingkan output dengan/tanpa `RUST_LOG`.
//! 2. Ganti `dbg!(harga)` menjadi `dbg!(&harga)` dan lihat perbedaan tipe pada
//!    return value: masih `&i32` untuk yang kedua.
//! 3. Ubah `with_max_level` menjadi `with_env_filter` saja tanpa fallback, lalu
//!    jalankan tanpa `RUST_LOG`. Output log hilang — inilah perilaku default
//!    filter kosong.
//!
//! ## Latihan
//!
//! Tambahkan span `tracing::info_span!("request", id)` dengan `#[instrument]`-style
//! manual memakai `let _guard = span.enter();` di dalam loop, lalu bandingkan
//! output dengan tanpa span.
//!
//! ## Kesalahan umum
//!
//! Meninggalkan `dbg!` di kode produksi. Ia menulis ke stderr dan bisa
//! membocorkan data sensitif (token, isi request). Kebiasaan aman: cari dengan
//! `grep -rn 'dbg!' src/` sebelum commit. Selain itu, memakai `println!` untuk
//! log aplikasi membuat output tidak bisa difilter — gunakan `tracing`.

use tracing::{info, info_span};

fn hitung(item: &[i32]) -> i32 {
    let mut total = 0;
    let span = info_span!("hitung", total, jumlah_item = item.len());
    let _guard = span.enter();
    info!("sedang menghitung");

    for (i, harga) in item.iter().enumerate() {
        total += harga;
        // `id` dipakai sebagai field terstruktur, bukan interpolasi string.
        info!(id = i + 1, total, "berikutnya");
    }

    info!("selesai");
    total
}

fn main() {
    // Filter default `info`, bisa diubah lewat RUST_LOG.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    let harga = dbg!(1500);
    let total = hitung(&[harga, 1500]);
    println!("hasil = {total}");
}
