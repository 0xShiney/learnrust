//! # Lesson 11.16 — Pembatalan, timeout, dan graceful shutdown
//!
//! **Difficulty:** Lanjutan · **Fase:** 11-async-and-tokio
//! **Konsep:** drop = cancellation, `abort`, shutdown signal, drain task
//! **Prasyarat:** `tokio15`
//! **Jalankan:** `cargo run --example tokio16`
//! **Hasil belajar:** kamu bisa menghentikan pekerjaan async dengan aman, dan
//! menutup service tanpa memotong pekerjaan yang sedang berjalan.
//!
//! ## Penjelasan
//!
//! Di Rust, **membatalkan future = men-drop-nya**. Tidak ada `cancel()` khusus
//! pada future; ketika future di-drop, state machine-nya dibuang di titik
//! `await` terakhir. Beberapa cara membatalkan:
//!
//! | Cara | Efek |
//! | --- | --- |
//! | `drop(future)` / keluar dari scope | batal, tanpa menunggu |
//! | `handle.abort()` | minta task dihentikan; `await` menghasilkan `JoinError::is_cancelled()` |
//! | `select!` dengan cabang shutdown | batal saat cabang lain menang |
//! | `timeout(d, fut)` | batal setelah `d` |
//!
//! **Penting:** pembatalan bisa terjadi di **tengah** operasi. Future yang
//! melakukan `write` sebagian bisa meninggalkan data setengah tertulis. Karena
//! itu operasi kritis sebaiknya dijalankan sebagai task `spawn` yang tidak
//! dibatalkan bersama parent (`abort` eksplisit hanya bila perlu).
//!
//! **Graceful shutdown** punya tiga langkah:
//!
//! 1. Berhenti menerima pekerjaan baru (tutup listener / hentikan loop).
//! 2. Beri tahu task yang berjalan untuk selesai (`watch`/`Notify`/`oneshot`).
//! 3. Tunggu task selesai, dengan batas waktu sebagai jaring pengaman.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! worker mulai
//! worker dibatalkan: true
//! timeout    : Err(deadline has elapsed)
//! shutdown   : sinyal diterima
//! worker     : menyelesaikan pekerjaan lalu berhenti
//! shutdown   : semua task selesai dalam batas waktu
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `abort()` dan `await` handle. Task `sleep(1s)` akan selesai normal;
//!    bandingkan durasinya.
//! 2. Ganti `timeout(30ms, ...)` menjadi 200 ms dan lihat hasilnya `Ok`.
//! 3. Hapus `drop(tx)` di bagian shutdown dan amati `rx.recv()` menggantung —
//!    contoh nyata kenapa pengirim harus di-drop.
//!
//! ## Latihan
//!
//! Buat "server" dengan loop `select!` yang menerima perintah dari channel,
//! tetapi keluar ketika channel shutdown menerima pesan. Sebelum keluar, ia
//! harus menyelesaikan pekerjaan yang sedang berjalan (simulasi dengan `sleep`).
//!
//! ## Kesalahan umum
//!
//! Mengandalkan `abort()` padahal pekerjaan menulis ke file/database. Task bisa
//! berhenti di tengah `write`, meninggalkan data korup. Gunakan protokol yang
//! aman (tulis ke file sementara lalu rename) atau sinyal shutdown koperatif
//! (task memeriksa flag di antara langkah).

use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};

#[tokio::main]
async fn main() {
    // --- 1. Pembatalan dengan abort ---
    let handle = tokio::spawn(async {
        println!("worker mulai");
        sleep(Duration::from_secs(1)).await;
        println!("worker selesai (tidak boleh tercetak)");
    });

    // Beri kesempatan worker mulai, lalu batalkan.
    sleep(Duration::from_millis(20)).await;
    handle.abort();
    let hasil = handle.await;
    println!(
        "worker dibatalkan: {}",
        hasil.as_ref().is_err_and(|e| e.is_cancelled())
    );

    // --- 2. Timeout sebagai pembatalan otomatis ---
    match timeout(Duration::from_millis(30), sleep(Duration::from_millis(500))).await {
        Ok(()) => println!("timeout    : selesai tepat waktu"),
        Err(e) => println!("timeout    : Err({e})"),
    }

    // --- 3. Graceful shutdown: beri tahu lewat channel, tunggu selesai ---
    let (tx, mut rx) = mpsc::channel::<()>(1);

    let worker = tokio::spawn(async move {
        // Tunggu sinyal shutdown.
        let _ = rx.recv().await;
        println!("shutdown   : sinyal diterima");
        // Selesaikan pekerjaan yang sedang berjalan.
        sleep(Duration::from_millis(40)).await;
        println!("worker     : menyelesaikan pekerjaan lalu berhenti");
    });

    // Kirim sinyal lalu drop sender agar recv() tidak menggantung.
    tx.send(()).await.expect("kirim shutdown gagal");
    drop(tx);

    match timeout(Duration::from_millis(500), worker).await {
        Ok(Ok(())) => println!("shutdown   : semua task selesai dalam batas waktu"),
        Ok(Err(e)) => println!("shutdown   : task error ({e})"),
        Err(_) => println!("shutdown   : timeout, paksa berhenti"),
    }
}
