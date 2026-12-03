//! # Lesson 12.01 — TCP: server dan client
//!
//! **Difficulty:** Menengah · **Fase:** 12-networking
//! **Konsep:** `TcpListener`, `TcpStream`, framing baris, thread per koneksi
//! **Prasyarat:** fase 11 (`tokio13` versi async)
//! **Jalankan:** `cargo run --example tcp1`
//! **Hasil belajar:** kamu bisa memakai TCP dengan API blocking standard library
//! dan memahami kenapa framing wajib dilakukan sendiri.
//!
//! ## Penjelasan
//!
//! TCP memberi **stream byte**, bukan pesan. Kalau client mengirim "halo" lalu
//! "dunia", server bisa menerimanya sebagai satu potongan `"halodunia"`, atau
//! terpecah menjadi `"ha"`, `"lodunia"`. Karena itu setiap protokol perlu aturan
//! batas pesan (**framing**):
//!
//! - newline (`\n`) — sederhana, dipakai contoh ini,
//! - panjang di awal (`4:halo`),
//! - format biner dengan header (HTTP, protobuf, ...).
//!
//! Versi blocking ini cocok untuk alat internal dan pembelajaran. Untuk server
//! dengan banyak koneksi, gunakan versi async (`tokio13`) atau thread pool.
//!
//! Alur contoh: server `bind` ke port acak, lalu satu thread menerima koneksi
//! dan membalas. Client (di thread utama) mengirim dua pesan dan membaca dua
//! balasan.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! server di 127.0.0.1:<port>
//! server menerima: "halo"
//! server menerima: "dunia"
//! client menerima: "ECHO: halo"
//! client menerima: "ECHO: dunia"
//! selesai
//! ```
//!
//! Port berbeda setiap kali dijalankan. Urutan baris server/client bisa
//! berselang-seling.
//!
//! ## Eksperimen
//!
//! 1. Kirim pesan tanpa `\n` dari client. Server akan menunggu lebih banyak data
//!    (`read_line` belum menemukan batas) — bukti bahwa framing adalah kontrak.
//! 2. Ubah server agar membalas dengan huruf kapital memakai `to_uppercase()`.
//! 3. Tambahkan `set_read_timeout(Some(Duration::from_secs(1)))` pada stream
//!    server dan amati error `WouldBlock` bila client diam.
//!
//! ## Latihan
//!
//! Ubah protokolnya menjadi "satu request per koneksi": client mengirim satu
//! baris, server membalas satu baris, lalu koneksi ditutup. Bandingkan jumlah
//! kode dengan versi banyak pesan per koneksi.
//!
//! ## Kesalahan umum
//!
//! Menganggap `read` mengembalikan satu pesan utuh. Selain masalah framing,
//! `read` bisa mengembalikan `Ok(0)` yang berarti koneksi ditutup — bukan error.
//! Kode yang tidak menangani `Ok(0)` akan berputar tanpa henti.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

/// Server: terima satu koneksi, balas setiap baris dengan "ECHO: ...".
fn jalankan_server(listener: TcpListener) {
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // Satu thread per koneksi: sederhana, cukup untuk contoh.
                thread::spawn(move || tangani(stream));
            }
            Err(e) => eprintln!("accept gagal: {e}"),
        }
    }
}

fn tangani(stream: TcpStream) {
    // BufReader membungkus stream agar bisa dibaca per baris.
    let reader = BufReader::new(stream.try_clone().expect("clone stream gagal"));
    let mut writer = stream;
    let mut lines = reader.lines();

    while let Some(Ok(line)) = lines.next() {
        println!("server menerima: {line:?}");
        if line.trim() == "QUIT" {
            break;
        }
        // Tulis balasan + newline sebagai batas pesan.
        if writeln!(writer, "ECHO: {line}").is_err() {
            break;
        }
        let _ = writer.flush();
    }
}

fn main() {
    // Port 0 -> OS memilihkan port bebas.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind gagal");
    let alamat = listener.local_addr().expect("local_addr gagal");
    println!("server di {alamat}");

    thread::spawn(move || jalankan_server(listener));

    // Client: sambung dan kirim dua pesan.
    let stream = TcpStream::connect(alamat).expect("connect gagal");
    let mut writer = stream.try_clone().expect("clone gagal");
    let reader = BufReader::new(stream);
    let mut lines = reader.lines();

    for pesan in ["halo", "dunia"] {
        writeln!(writer, "{pesan}").expect("gagal menulis");
        writer.flush().expect("gagal flush");
        if let Some(Ok(balasan)) = lines.next() {
            println!("client menerima: {balasan:?}");
        }
    }

    // Tutup koneksi dengan sopan.
    writeln!(writer, "QUIT").expect("gagal menulis");
    let _ = writer.flush();
    println!("selesai");
}
