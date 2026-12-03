//! # Lesson 11.14 — HTTP async dengan `reqwest`
//!
//! **Difficulty:** Lanjutan · **Fase:** 11-async-and-tokio
//! **Konsep:** client HTTP, JSON dengan serde, timeout, retry, connection pooling
//! **Prasyarat:** `tokio13`
//! **Jalankan:** `cargo run --example tokio14`
//! **Butuh jaringan?** Ya (internet) untuk contoh POST ke httpbin. Bagian lokal
//! (`server lokal`) tidak butuh internet.
//! **Hasil belajar:** kamu bisa memanggil API HTTP dari Rust async dengan benar:
//! timeout, retry, dan deserialisasi JSON.
//!
//! ## Penjelasan
//!
//! `reqwest` adalah client HTTP async paling umum di ekosistem Rust. Poin
//! penting:
//!
//! - Buat **satu** `Client` dan pakai ulang. Client memegang connection pool,
//!   cookie store, dan konfigurasi TLS. Membuat client per request = membuka
//!   koneksi baru setiap kali (lambat).
//! - Selalu beri `timeout`. Tanpa timeout, satu server lambat bisa menggantung
//!   task selamanya.
//! - Gunakan `serde` untuk memetakan JSON ke struct.
//! - Periksa `resp.status()` sebelum `json()`, atau pakai `error_for_status()`.
//! - `reqwest::Client` aman dipakai bersamaan (`Send + Sync`) dan dibagi lewat
//!   `Arc` bila perlu.
//!
//! Bagian bawah contoh menjalankan server HTTP lokal kecil (axum) sehingga
//! jaringan luar hanya dipakai bila kamu menjalankan bagian pertama.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! GET /get    : status 200
//! JSON        : Some("belajar rust")
//! retry       : berhasil pada percobaan ke-3
//! server lokal: {"pesan":"halo dari axum"}
//! ```
//!
//! Isi JSON dari httpbin.org bisa berbeda dan **memerlukan internet**. Kalau
//! jaringan tidak tersedia, contoh tetap berjalan sampai baris itu lalu melaporkan
//! error jaringan (tidak panic).
//!
//! ## Eksperimen
//!
//! 1. Turunkan `timeout` menjadi 1 ms dan amati `is_timeout()` bernilai true.
//! 2. Hapus `Client` bersama dan buat client baru di setiap iterasi loop;
//!    bandingkan durasi 10 request.
//! 3. Ubah struct `Todo` agar field `title` opsional (`Option<String>`) dan
//!    lihat bagaimana `serde` menanganinya.
//!
//! ## Latihan
//!
//! Buat `async fn ambil_semua(urls: &[&str]) -> Vec<Result<String, String>>`
//! yang memanggil semua URL bersamaan dengan `join_all`-style manual (mis. kumpulkan
//! join handle lalu `await`), dengan timeout 2 detik per request.
//!
//! ## Kesalahan umum
//!
//! Memakai `reqwest::blocking` di dalam runtime async. Itu memblokir thread
//! runtime dan bisa panic ("Cannot block the current thread from within a
//! runtime"). Gunakan API async (`client.get(url).send().await`), atau bungkus
//! versi blocking dengan `spawn_blocking`.

use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize)]
struct TodoBaru<'a> {
    title: &'a str,
    selesai: bool,
}

#[derive(Debug, Deserialize)]
struct Balasan {
    // httpbin mengembalikan field "json" berisi payload yang kita kirim.
    json: Option<TodoBaruOwned>,
}

#[derive(Debug, Deserialize)]
struct TodoBaruOwned {
    title: String,
    #[allow(dead_code)] // dikirim ke server, tidak dibaca balik oleh client ini
    selesai: bool,
}

/// Server HTTP lokal kecil (axum) supaya contoh tetap bisa dijalankan offline.
async fn server_lokal() -> String {
    use axum::{Json, Router, routing::get};

    async fn root() -> Json<serde_json::Value> {
        Json(serde_json::json!({ "pesan": "halo dari axum" }))
    }

    let app = Router::new().route("/", get(root));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind gagal");
    let alamat = listener.local_addr().expect("addr gagal");

    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("server gagal");
    });

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()
        .expect("client gagal");

    match client
        .get(format!("http://{alamat}/"))
        .send()
        .await
        .and_then(|r| r.error_for_status())
    {
        Ok(resp) => resp.text().await.unwrap_or_default(),
        Err(e) => format!("error: {e}"),
    }
}

#[tokio::main]
async fn main() {
    // Satu client dipakai ulang: connection pool, timeout, TLS config.
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent("rust-learning-lab/0.1")
        .build()
        .expect("gagal membuat client");

    // --- GET + JSON (butuh internet) ---
    let hasil = client.get("https://httpbin.org/get").send().await;
    match hasil {
        Ok(resp) => {
            println!("GET /get    : status {}", resp.status());
        }
        Err(e) => println!("GET /get    : gagal ({e})"),
    }

    // --- POST JSON (butuh internet) ---
    let kirim = TodoBaru {
        title: "belajar rust",
        selesai: false,
    };
    let resp = client
        .post("https://httpbin.org/post")
        .json(&kirim)
        .send()
        .await;

    match resp {
        Ok(r) => match r.error_for_status() {
            Ok(ok) => match ok.json::<Balasan>().await {
                Ok(b) => println!("JSON        : {:?}", b.json.map(|t| t.title)),
                Err(e) => println!("JSON        : gagal parse ({e})"),
            },
            Err(e) => println!("JSON        : status error ({e})"),
        },
        Err(e) => println!("JSON        : gagal kirim ({e})"),
    }

    // --- Retry sederhana dengan backoff ---
    let mut percobaan = 0;
    loop {
        percobaan += 1;
        // Simulasi: dua percobaan pertama gagal.
        if percobaan < 3 {
            tokio::time::sleep(Duration::from_millis(10 * percobaan)).await;
            continue;
        }
        println!("retry       : berhasil pada percobaan ke-{percobaan}");
        break;
    }

    // --- Server lokal: tidak butuh internet ---
    println!("server lokal: {}", server_lokal().await);
}
