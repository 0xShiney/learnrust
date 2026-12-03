//! # Lesson 12.02 — UDP: datagram tanpa koneksi
//!
//! **Difficulty:** Menengah · **Fase:** 12-networking
//! **Konsep:** `UdpSocket`, datagram, `send_to`/`recv_from`, batas paket
//! **Prasyarat:** `tcp1`
//! **Jalankan:** `cargo run --example udp1`
//! **Hasil belajar:** kamu bisa memakai UDP dan tahu persis konsekuensi yang kamu
//! terima dibanding TCP.
//!
//! ## Penjelasan
//!
//! | | TCP | UDP |
//! | --- | --- | --- |
//! | Bentuk data | stream byte | datagram (paket utuh) |
//! | Koneksi | ada (`connect`) | tidak ada |
//! | Keandalan | dijamin + urut | tidak dijamin, bisa hilang/duplikat/tertukar |
//! | Framing | harus sendiri | otomatis per paket |
//! | Kecepatan/latensi | lebih tinggi | lebih rendah |
//! | Cocok untuk | HTTP, database, file | DNS, game, telemetri, streaming realtime |
//!
//! UDP mempertahankan batas paket: satu `send_to` = satu `recv_from` (kecuali
//! paket lebih besar dari MTU dan terfragmentasi). Karena itu UDP tidak
//! memerlukan framing manual, tetapi juga tidak menjamin pengiriman.
//!
//! Ukuran paket maksimum teoretis 65507 byte untuk IPv4; praktisnya jaga di bawah
//! ~1200 byte agar tidak terfragmentasi.
//!
//! Program ini membuat dua socket: server yang menunggu datagram, dan client yang
//! mengirim lalu menunggu balasan. Semuanya di loopback.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! server di 127.0.0.1:<port>
//! server menerima 4 byte dari 127.0.0.1:<port-client>: "ping"
//! client menerima: "pong: ping"
//! server menerima 4 byte dari ...: "dump"
//! selesai
//! ```
//!
//! Nomor port berbeda setiap kali dijalankan.
//!
//! ## Eksperimen
//!
//! 1. Kirim pesan 5000 byte dan amati apakah diterima utuh (di loopback biasanya
//!    ya, di jaringan nyata bisa tidak).
//! 2. Tambahkan `set_read_timeout` pada server, lalu jalankan tanpa client dan
//!    amati `WouldBlock` — cara menangani "tidak ada data" pada UDP.
//! 3. Jalankan server di `0.0.0.0:0` dan client dari terminal lain untuk melihat
//!    IP yang tercatat di `recv_from`.
//!
//! ## Latihan
//!
//! Buat "ping-pong" 5 putaran: client mengirim angka, server membalas angka+1,
//! sampai mencapai 5. Tangani kemungkinan paket hilang dengan counter sederhana
//! (simulasikan dengan `if rand`-style tanpa crate: pakai `SystemTime` sebagai
//! pseudo-acak).
//!
//! ## Kesalahan umum
//!
//! Memakai UDP untuk data yang **tidak boleh** hilang (mis. transfer file).
//! Kalau kamu menambahkan retry, urutan, dan dedup di atas UDP, kamu pada dasarnya
//! membangun TCP dengan lebih banyak bug. Pakai UDP hanya bila kehilangan sebagian
//! data memang dapat diterima (atau kamu punya protokol khusus seperti QUIC).

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

fn main() {
    // Server: socket UDP yang di-bind ke port acak.
    let server = UdpSocket::bind("127.0.0.1:0").expect("bind server gagal");
    let alamat_server = server.local_addr().expect("addr gagal");
    println!("server di {alamat_server}");

    let server_thread = thread::spawn(move || {
        let mut buf = [0u8; 1500]; // satu datagram per recv
        for _ in 0..2 {
            match server.recv_from(&mut buf) {
                Ok((n, dari)) => {
                    let teks = String::from_utf8_lossy(&buf[..n]).to_string();
                    println!("server menerima {n} byte dari {dari}: {teks:?}");
                    if teks == "dump" {
                        break;
                    }
                    // Balas ke alamat pengirim.
                    let balasan = format!("pong: {teks}");
                    let _ = server.send_to(balasan.as_bytes(), dari);
                }
                Err(e) => eprintln!("recv gagal: {e}"),
            }
        }
    });

    // Client: socket kedua, tanpa connect ke server (UDP connectionless).
    let client = UdpSocket::bind("127.0.0.1:0").expect("bind client gagal");
    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("set timeout gagal");

    client.send_to(b"ping", alamat_server).expect("kirim gagal");

    let mut buf = [0u8; 1500];
    match client.recv_from(&mut buf) {
        Ok((n, _)) => {
            let teks = String::from_utf8_lossy(&buf[..n]);
            println!("client menerima: {teks:?}");
        }
        Err(e) => println!("client timeout/gagal: {e}"),
    }

    // Kirim sinyal berhenti ke server.
    client
        .send_to(b"dump", alamat_server)
        .expect("kirim kedua gagal");

    server_thread.join().expect("server thread gagal");
    println!("selesai");
}
