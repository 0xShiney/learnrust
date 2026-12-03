//! # Latihan Intermediate 4 — TCP client dengan timeout dan retry
//!
//! **Tingkat:** Menengah · **Prasyarat:** fase 12 (`tcp1`, `retry1`)
//! **Jalankan:** `cargo run --example ex_net`
//! **Solusi:** `exercises/intermediate/solutions/ex_net.rs`
//! **Butuh jaringan?** Tidak — contoh memakai server lokal di 127.0.0.1.
//!
//! ## Tugas
//!
//! Buat client "echo" yang:
//!
//! 1. Menjalankan server echo sederhana di task terpisah (`tokio::spawn`) pada
//!    port acak (`TcpListener::bind("127.0.0.1:0")`).
//! 2. `kirim(alamat: SocketAddr, pesan: &str) -> Result<String, GalatNet>` dengan
//!    timeout 2 detik, mengirim satu baris, membaca satu baris balasan.
//! 3. `dengan_retry(n: u32, ...)` — coba ulang maksimal `n` kali dengan jeda
//!    pendek (mis. 20 ms), hanya untuk error yang bersifat sementara.
//! 4. Cetak hasil untuk: pesan normal, dan pesan ke port yang tertutup (harus
//!    gagal dengan pesan jelas, bukan panic).
//!
//! `enum GalatNet { Io(std::io::Error), Timeout }` dengan `Display` yang ramah.

use std::net::SocketAddr;
use tokio::net::TcpListener;

#[derive(Debug)]
enum GalatNet {
    Io(std::io::Error),
    Timeout,
}

impl std::fmt::Display for GalatNet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GalatNet::Io(e) => write!(f, "kesalahan I/O: {e}"),
            GalatNet::Timeout => write!(f, "waktu habis (2 detik)"),
        }
    }
}

impl std::error::Error for GalatNet {}

/// TODO: jalankan server echo dan kembalikan alamatnya.
async fn mulai_server() -> std::io::Result<SocketAddr> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let alamat = listener.local_addr()?;
    tokio::spawn(async move {
        let _ = listener;
        // TODO: terima koneksi, baca satu baris, kirim balik.
    });
    Ok(alamat)
}

async fn kirim(alamat: SocketAddr, pesan: &str) -> Result<String, GalatNet> {
    // TODO: timeout + tulis baris + baca baris.
    // Contoh bentuk error I/O yang nanti kamu hasilkan:
    let _contoh_io = GalatNet::Io(std::io::Error::other("contoh"));
    let _ = (alamat, pesan);
    Err(GalatNet::Timeout)
}

async fn dengan_retry(alamat: SocketAddr, pesan: &str, n: u32) -> Result<String, GalatNet> {
    // TODO: loop percobaan dengan jeda.
    let _ = (alamat, pesan, n);
    Err(GalatNet::Timeout)
}

#[tokio::main]
async fn main() {
    let alamat = mulai_server().await.expect("server lokal gagal");
    println!("server di {alamat}");
    println!("hasil: {:?}", dengan_retry(alamat, "halo", 3).await);

    let tertutup: SocketAddr = "127.0.0.1:1".parse().expect("alamat valid");
    match kirim(tertutup, "halo").await {
        Ok(balasan) => println!("tak terduga: {balasan}"),
        Err(e) => println!("gagal seperti diharapkan: {e}"),
    }
}
