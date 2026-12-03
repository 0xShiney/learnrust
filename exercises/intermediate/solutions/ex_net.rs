//! # Solusi Intermediate 4 — TCP client dengan timeout dan retry
//!
//! **Jalankan:** `cargo run --example sol_ex_net`

use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

const BATAS_WAKTU: Duration = Duration::from_secs(2);

#[derive(Debug)]
enum GalatNet {
    Io(std::io::Error),
    Timeout,
}

impl std::fmt::Display for GalatNet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GalatNet::Io(e) => write!(f, "kesalahan I/O: {e}"),
            GalatNet::Timeout => write!(f, "waktu habis ({BATAS_WAKTU:?})"),
        }
    }
}

impl std::error::Error for GalatNet {}

impl From<std::io::Error> for GalatNet {
    fn from(e: std::io::Error) -> Self {
        GalatNet::Io(e)
    }
}

/// Menjalankan server echo (satu baris per koneksi).
async fn mulai_server() -> std::io::Result<SocketAddr> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let alamat = listener.local_addr()?;

    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let (baca, mut tulis) = stream.into_split();
                let mut baris = String::new();
                let mut reader = BufReader::new(baca);
                if reader.read_line(&mut baris).await.unwrap_or(0) > 0 {
                    let _ = tulis.write_all(baris.as_bytes()).await;
                    let _ = tulis.flush().await;
                }
            });
        }
    });

    Ok(alamat)
}

async fn kirim(alamat: SocketAddr, pesan: &str) -> Result<String, GalatNet> {
    let kerja = async {
        let stream = TcpStream::connect(alamat).await?;
        let (baca, mut tulis) = stream.into_split();

        tulis.write_all(pesan.as_bytes()).await?;
        tulis.write_all(b"\n").await?;
        tulis.flush().await?;

        let mut baris = String::new();
        BufReader::new(baca).read_line(&mut baris).await?;

        Ok::<String, std::io::Error>(baris.trim_end().to_string())
    };

    match timeout(BATAS_WAKTU, kerja).await {
        Ok(Ok(balasan)) => Ok(balasan),
        Ok(Err(e)) => Err(GalatNet::Io(e)),
        Err(_) => Err(GalatNet::Timeout),
    }
}

async fn dengan_retry(alamat: SocketAddr, pesan: &str, n: u32) -> Result<String, GalatNet> {
    let mut terakhir = GalatNet::Timeout;
    for percobaan in 1..=n {
        match kirim(alamat, pesan).await {
            Ok(balasan) => {
                println!("berhasil pada percobaan {percobaan}/{n}");
                return Ok(balasan);
            }
            Err(e) => {
                println!("percobaan {percobaan}/{n} gagal: {e}");
                terakhir = e;
                // Jeda bertambah linear; cukup untuk demo (backoff sungguhan
                // memakai exponential + jitter).
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
    }
    Err(terakhir)
}

#[tokio::main]
async fn main() {
    let alamat = mulai_server().await.expect("server lokal gagal");
    println!("server di {alamat}");

    match dengan_retry(alamat, "halo", 3).await {
        Ok(b) => println!("balasan: {b:?}"),
        Err(e) => println!("gagal total: {e}"),
    }

    let tertutup: SocketAddr = "127.0.0.1:1".parse().expect("alamat valid");
    match kirim(tertutup, "halo").await {
        Ok(b) => println!("tak terduga: {b}"),
        Err(e) => println!("gagal seperti diharapkan: {e}"),
    }
}
