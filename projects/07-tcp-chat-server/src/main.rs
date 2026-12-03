//! Proyek 7 — TCP chat server
//!
//! Server chat sederhana: setiap pesan dari satu klien disiarkan ke semua klien
//! lain memakai `tokio::sync::broadcast`. Lihat `projects/README.md`.
//!
//! ```bash
//! cargo run --bin tcp-chat-server               # server di 0.0.0.0:4000
//! cargo run --bin tcp-chat-server -- --demo     # uji otomatis, lalu keluar
//! ```
//!
//! Untuk mencoba manual, buka dua terminal:
//!
//! ```bash
//! nc 127.0.0.1 4000      # terminal 1
//! nc 127.0.0.1 4000      # terminal 2
//! ```

use clap::Parser;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;

#[derive(Parser, Debug)]
#[command(name = "tcp-chat-server", about = "Server chat TCP dengan broadcast")]
struct Args {
    /// Port yang didengarkan
    #[arg(long, default_value_t = 4000)]
    port: u16,
    /// Jalankan dua klien uji, cetak transkrip, lalu keluar
    #[arg(long)]
    demo: bool,
    /// Batas waktu demo (detik)
    #[arg(long, default_value_t = 10)]
    batas_demo: u64,
}

const KAPASITAS: usize = 64;

async fn tangani(stream: TcpStream, id: usize, tx: broadcast::Sender<String>) {
    let (baca, mut tulis) = stream.into_split();
    let mut baris = BufReader::new(baca).lines();
    let mut rx = tx.subscribe();

    let _ = tulis
        .write_all(b"selamat datang. kirim pesan apa saja.\n")
        .await;

    loop {
        tokio::select! {
            // Pesan masuk dari klien ini.
            pesan = baris.next_line() => {
                match pesan {
                    Ok(Some(teks)) => {
                        let teks = teks.trim();
                        if teks.is_empty() {
                            continue;
                        }
                        let kirim = format!("klien-{id}: {teks}");
                        // Tanpa penerima lain, `send` mengembalikan Err: abaikan.
                        let _ = tx.send(kirim);
                    }
                    Ok(None) => break,
                    Err(_) => break,
                }
            }
            // Pesan dari klien lain.
            terima = rx.recv() => {
                match terima {
                    Ok(pesan) => {
                        if tulis.write_all(format!("{pesan}\n").as_bytes()).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        let _ = tulis.write_all(format!("[tertinggal {n} pesan]\n").as_bytes()).await;
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }

    let _ = tx.send(format!("klien-{id} keluar"));
}

async fn jalankan_server(listener: TcpListener, tx: broadcast::Sender<String>) -> u16 {
    let alamat = listener.local_addr().expect("alamat lokal");
    println!("server mendengarkan di {alamat}");
    println!("uji cepat: nc 127.0.0.1 {}", alamat.port());

    let mut id = 0;
    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                id += 1;
                println!("klien-{id} terhubung");
                let tx = tx.clone();
                tokio::spawn(tangani(stream, id, tx));
            }
            Err(e) => {
                eprintln!("accept gagal: {e}");
                break;
            }
        }
    }
    alamat.port()
}

/// Klien uji: kirim satu pesan, lalu tunggu balasan dari klien lain.
async fn klien_uji(alamat: SocketAddr, nama: &str, pesan: &str) -> std::io::Result<()> {
    let stream = TcpStream::connect(alamat).await?;
    let (baca, mut tulis) = stream.into_split();
    let mut baris = BufReader::new(baca).lines();

    // Baris sambutan.
    let _ = baris.next_line().await?;
    tulis.write_all(format!("{pesan}\n").as_bytes()).await?;
    tulis.flush().await?;
    println!("{nama} mengirim : {pesan}");

    // Tunggu pesan siaran (bisa dari dirinya sendiri atau klien lain).
    if let Ok(Some(terima)) = baris.next_line().await {
        println!("{nama} menerima: {terima}");
    }
    Ok(())
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let args = Args::parse();

    let listener = match TcpListener::bind(("127.0.0.1", args.port)).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: tidak bisa bind port {}: {e}", args.port);
            return std::process::ExitCode::FAILURE;
        }
    };

    let (tx, _rx) = broadcast::channel::<String>(KAPASITAS);

    if !args.demo {
        // Mode server biasa: berjalan sampai Ctrl+C.
        let tx2 = tx.clone();
        tokio::select! {
            _ = jalankan_server(listener, tx2) => {}
            _ = tokio::signal::ctrl_c() => println!("server dihentikan"),
        }
        return std::process::ExitCode::SUCCESS;
    }

    // Mode demo: pakai port acak, jalankan dua klien, lalu berhenti.
    let alamat = listener.local_addr().expect("alamat lokal");
    let tx2 = tx.clone();
    tokio::spawn(async move {
        let _ = jalankan_server(listener, tx2).await;
    });

    let demo = async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let a = tokio::spawn(klien_uji(alamat, "klien-A", "halo dari A"));
        tokio::time::sleep(Duration::from_millis(30)).await;
        let b = tokio::spawn(klien_uji(alamat, "klien-B", "halo dari B"));

        for hasil in [a.await, b.await] {
            if let Err(e) = hasil {
                eprintln!("klien gagal: {e}");
            }
        }
    };

    match tokio::time::timeout(Duration::from_secs(args.batas_demo), demo).await {
        Ok(()) => println!("demo selesai"),
        Err(_) => eprintln!("demo melewati batas {} detik", args.batas_demo),
    }

    std::process::ExitCode::SUCCESS
}
