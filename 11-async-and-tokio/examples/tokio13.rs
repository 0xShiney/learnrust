//! # Lesson 11.13 — TCP async: server dan client
//!
//! **Difficulty:** Lanjutan · **Fase:** 11-async-and-tokio
//! **Konsep:** `TcpListener`, `TcpStream`, framing baris, task per koneksi
//! **Prasyarat:** `tokio12`
//! **Jalankan:** `cargo run --example tokio13`
//! **Hasil belajar:** kamu bisa membangun server TCP yang melayani banyak
//! koneksi bersamaan, dan client yang berbicara dengannya.
//!
//! ## Penjelasan
//!
//! Server TCP async memiliki pola tetap:
//!
//! ```text
//! let listener = TcpListener::bind("127.0.0.1:0").await?;
//! loop {
//!     let (stream, addr) = listener.accept().await?;
//!     tokio::spawn(handle(stream, addr));   // satu task per koneksi
//! }
//! ```
//!
//! `bind("127.0.0.1:0")` meminta port acak dari OS; `local_addr()` memberi tahu
//! port sebenarnya. Ini membuat contoh bisa dijalankan tanpa konflik port.
//!
//! TCP adalah **stream byte**, bukan pesan: kamu harus menentukan sendiri batas
//! pesan (*framing*). Cara paling sederhana: baris baru (`read_line`). Protokol
//! nyata memakai header panjang atau format seperti HTTP.
//!
//! Contoh ini menjalankan server echo di latar belakang, lalu tiga client
//! mengirim pesan bersamaan. Karena server memakai `spawn` per koneksi, ketiganya
//! dilayani bersamaan.
//!
//! Contoh ini **tidak butuh internet** — semuanya di loopback.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! server mendengarkan di 127.0.0.1:<port>
//! client 1 terima: ECHO: halo
//! client 2 terima: ECHO: dunia
//! client 3 terima: ECHO: rust
//! semua client selesai
//! ```
//!
//! Nomor port berbeda setiap kali dijalankan.
//!
//! ## Eksperimen
//!
//! 1. Ubah `handle` agar membalik teks (`.chars().rev()`), lalu jalankan lagi.
//! 2. Tambahkan protokol: pesan `QUIT` menyebabkan server menutup koneksi
//!    (`break` dari loop).
//! 3. Batasi jumlah koneksi bersamaan dengan `Semaphore` (tokio10) dan amati
//!    bahwa client ke-4 menunggu.
//!
//! ## Latihan
//!
//! Ubah server menjadi kalkulator: client mengirim `"2+3"` dan server membalas
//! `"5"`. Tangani input tidak valid dengan balasan `"ERR"`. Lihat juga
//! `projects/07-tcp-chat-server` untuk versi lebih lengkap.
//!
//! ## Kesalahan umum
//!
//! Membaca dari socket dengan asumsi satu `read` = satu pesan. TCP bisa
//! menggabungkan atau memecah data. Selalu pakai framing (baris baru / panjang
//! eksplisit) dan tangani `Ok(0)` sebagai koneksi ditutup. Selain itu, jangan
//! lupa memanggil `accept` di loop — server yang hanya menerima satu koneksi lalu
//! berhenti adalah bug klasik.

use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::sleep;

/// Menangani satu koneksi: baca baris, balas dengan prefix ECHO.
async fn handle(mut stream: TcpStream) {
    let (reader, mut writer) = stream.split();
    let mut lines = BufReader::new(reader).lines();

    while let Ok(Some(line)) = lines.next_line().await {
        let balasan = format!("ECHO: {line}\n");
        if writer.write_all(balasan.as_bytes()).await.is_err() {
            break;
        }
    }
}

/// Client: kirim satu pesan, baca balasannya.
async fn client(port: u16, pesan: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port))
        .await
        .expect("gagal connect");
    // `split` meminjam stream secara mutable dan menghasilkan dua half.
    let (reader, mut writer) = stream.split();
    writer
        .write_all(format!("{pesan}\n").as_bytes())
        .await
        .expect("gagal mengirim");

    let mut lines = BufReader::new(reader).lines();
    lines
        .next_line()
        .await
        .expect("gagal membaca")
        .unwrap_or_default()
}

#[tokio::main]
async fn main() {
    // Port 0 = minta OS memilihkan port yang bebas.
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind gagal");
    let port = listener.local_addr().expect("local_addr gagal").port();
    println!("server mendengarkan di 127.0.0.1:{port}");

    // Server berjalan di task terpisah: satu task per koneksi.
    tokio::spawn(async move {
        loop {
            let Ok((stream, _addr)) = listener.accept().await else {
                break;
            };
            tokio::spawn(handle(stream));
        }
    });

    // Beri waktu server siap (biasanya tidak perlu, tapi membuat contoh stabil).
    sleep(Duration::from_millis(10)).await;

    // Tiga client bersamaan.
    let (a, b, c) = tokio::join!(
        client(port, "halo"),
        client(port, "dunia"),
        client(port, "rust")
    );
    println!("client 1 terima: {a}");
    println!("client 2 terima: {b}");
    println!("client 3 terima: {c}");
    println!("semua client selesai");
}
