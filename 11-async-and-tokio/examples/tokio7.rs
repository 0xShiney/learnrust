//! # Lesson 11.07 — `tokio::select!`
//!
//! **Difficulty:** Menengah–Lanjutan · **Fase:** 11-async-and-tokio
//! **Konsep:** menunggu yang pertama selesai, `else` branch, membatalkan future
//! **Prasyarat:** `tokio6`
//! **Jalankan:** `cargo run --example tokio7`
//! **Hasil belajar:** kamu bisa memilih hasil dari beberapa future yang berlomba,
//! dan menjelaskan konsekuensi pembatalan pada future yang kalah.
//!
//! ## Penjelasan
//!
//! `select!` mem-poll beberapa future sekaligus dan **selesai ketika satu**
//! di antaranya siap. Future lain **di-drop** (dibatalkan) saat itu.
//!
//! ```text
//! tokio::select! {
//!     v = rx.recv() => { /* pesan datang lebih dulu */ }
//!     _ = tokio::time::sleep(d) => { /* timeout */ }
//! }
//! ```
//!
//! Secara default pemilihan bersifat **acak** di antara cabang yang siap, supaya
//! tidak ada cabang yang selalu menang (menghindari starvation). Kamu bisa
//! mengubahnya dengan `biased;` di awal blok — cabang pertama diperiksa lebih
//! dulu.
//!
//! `else => { ... }` dijalankan bila **semua** cabang tidak bisa diselesaikan
//! (mis. semua channel ditutup).
//!
//! Bahaya: membatalkan future di tengah jalan bisa meninggalkan pekerjaan
//! setengah jadi. Untuk operasi yang harus atomik (menulis file, transaksi),
//! bungkus dalam task `spawn` agar tidak dibatalkan begitu saja, lalu baca
//! hasilnya lewat handle.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! pemenang   : cepat selesai (20 ms)
//! timeout    : operasi lambat (timeout 50 ms)
//! channel    : pesan: halo
//! channel    : semua tertutup
//! ```
//!
//! Cabang `sleep(100ms)` tidak pernah menang di contoh ini karena channel sudah
//! tertutup lebih dulu.
//!
//! ## Eksperimen
//!
//! 1. Tambahkan `biased;` lalu jalankan 5 kali. Tanpa `biased`, pemenang bisa
//!    berganti-ganti bila dua cabang siap bersamaan.
//! 2. Tukar durasi `lambat` dan `timeout` sehingga operasi selesai lebih dulu.
//!    Cabang pertama yang menang berubah.
//! 3. Buat `tx` yang ditutup di awal (drop) dan amati cabang `else` berjalan.
//!
//! ## Latihan
//!
//! Buat loop yang menunggu channel dari "sensor" tetapi berhenti bila tidak ada
//! data selama 100 ms (idle timeout) memakai `select!` di dalam `loop` + `break`.
//!
//! ## Kesalahan umum
//!
//! Memakai `select!` di dalam loop dan berharap future yang kalah "dilanjutkan"
//! nanti. Future yang kalah sudah di-drop. Kalau kamu butuh melanjutkan pekerjaan
//! yang sama, simpan future-nya di luar loop (mis. `let mut f = Box::pin(...)`)
//! dan panggil ulang `select!` dengan future yang sama.

use tokio::sync::mpsc;
use tokio::time::{Duration, sleep};

async fn cepat() -> &'static str {
    sleep(Duration::from_millis(20)).await;
    "cepat selesai"
}

async fn lambat() -> &'static str {
    sleep(Duration::from_millis(200)).await;
    "lambat selesai"
}

#[tokio::main]
async fn main() {
    // 1. Dua future berlomba; yang kalah dibatalkan.
    tokio::select! {
        hasil = cepat() => println!("pemenang   : {hasil} (20 ms)"),
        hasil = lambat() => println!("pemenang   : {hasil}"),
    }

    // 2. Pola timeout manual.
    tokio::select! {
        hasil = lambat() => println!("selesai    : {hasil}"),
        _ = sleep(Duration::from_millis(50)) => {
            println!("timeout    : operasi lambat (timeout 50 ms)");
        }
    }

    // 3. select! pada channel + cabang else ketika semua pengirim hilang.
    let (tx, mut rx) = mpsc::channel::<String>(4);
    tx.send(String::from("halo")).await.expect("kirim gagal");
    drop(tx); // tutup channel setelah satu pesan

    // Pola umum: terima pesan, tetapi berhenti bila channel tertutup atau idle.
    loop {
        tokio::select! {
            pesan = rx.recv() => match pesan {
                Some(p) => println!("channel    : pesan: {p}"),
                None => {
                    println!("channel    : semua tertutup");
                    break;
                }
            },
            _ = sleep(Duration::from_millis(100)) => {
                println!("channel    : idle 100 ms, berhenti");
                break;
            }
        }
    }
}
