//! # Lesson 12.03 — HTTP client: status, header, JSON
//!
//! **Difficulty:** Menengah · **Fase:** 12-networking
//! **Konsep:** request/response HTTP, status code, header, serde, error handling
//! **Prasyarat:** `tcp1`
//! **Jalankan:** `cargo run --example http_client1`
//! **Butuh jaringan?** Tidak. Contoh ini menjalankan server HTTP lokal (axum) di
//! port acak, lalu memanggilnya sendiri.
//! **Hasil belajar:** kamu bisa memanggil API HTTP dengan benar dan membaca
//! setiap bagian response.
//!
//! ## Penjelasan
//!
//! Response HTTP terdiri dari **status code**, **header**, dan **body**. Aturan
//! praktis:
//!
//! 1. Selalu periksa status sebelum mem-parsing body. Body error biasanya bukan
//!    JSON yang kamu harapkan.
//! 2. `error_for_status()` mengubah 4xx/5xx menjadi `Err`.
//! 3. Tetapkan `timeout` pada client.
//! 4. Baca header lewat `resp.headers().get("content-type")`.
//!
//! Contoh ini memakai `reqwest` (async) dan `serde` untuk JSON. Server lokal
//! mendefinisikan dua endpoint:
//!
//! - `GET /halo` → `{"pesan":"halo","kode":200}`
//! - `GET /error` → status 400 dengan `{"error":"permintaan buruk"}`
//!
//! ## Output yang diharapkan
//!
//! ```text
//! status     : 200 OK
//! content-type: application/json
//! body       : Halo { pesan: "halo", kode: 200 }
//! error      : status 400 -> permintaan buruk
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah path `/halo` menjadi `/tidak-ada` dan amati status 404.
//! 2. Hapus `.error_for_status()` dan lihat bahwa `json()` gagal dengan pesan
//!    yang membingungkan (bukan "404").
//! 3. Tambahkan header kustom `x-trace-id` di request dan baca kembali di server
//!    (perlu mengubah handler).
//!
//! ## Latihan
//!
//! Tambahkan endpoint `POST /echo` yang mengembalikan body yang dikirim, lalu
//! panggil dari client dengan JSON dan verifikasi hasilnya.
//!
//! ## Kesalahan umum
//!
//! Memanggil `.json::<T>()` tanpa memeriksa `content-type`. Bila server membalas
//! HTML error, `json()` gagal dengan pesan `expected value at line 1 column 1`
//! yang tidak menjelaskan apa pun. Periksa status dan content-type dulu.

use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
struct Halo {
    pesan: String,
    kode: u16,
}

#[derive(Debug, Serialize, Deserialize)]
struct Galat {
    error: String,
}

#[derive(Debug, Serialize)]
struct Ping {
    dari: String,
}

/// Server lokal kecil yang dipanggil oleh client di bawah.
async fn jalankan_server() -> std::net::SocketAddr {
    use axum::{Json, Router, http::StatusCode, routing::get};

    async fn halo() -> Json<Halo> {
        Json(Halo {
            pesan: String::from("halo"),
            kode: 200,
        })
    }

    async fn error() -> (StatusCode, Json<Galat>) {
        (
            StatusCode::BAD_REQUEST,
            Json(Galat {
                error: String::from("permintaan buruk"),
            }),
        )
    }

    let app = Router::new()
        .route("/halo", get(halo))
        .route("/error", get(error));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind gagal");
    let alamat = listener.local_addr().expect("addr gagal");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    alamat
}

#[tokio::main]
async fn main() {
    let alamat = jalankan_server().await;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .expect("client gagal");

    // 1. Request sukses.
    let resp = client
        .get(format!("http://{alamat}/halo"))
        .send()
        .await
        .expect("request gagal");

    println!("status     : {}", resp.status());
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
        .to_string();
    println!("content-type: {content_type}");

    // `error_for_status` membuat 4xx/5xx menjadi Err.
    let body: Halo = resp
        .error_for_status()
        .expect("status bukan 2xx")
        .json()
        .await
        .expect("json gagal");
    println!(
        "body       : Halo {{ pesan: {:?}, kode: {} }}",
        body.pesan, body.kode
    );

    // 2. Request yang gagal: status + body error.
    let resp = client
        .get(format!("http://{alamat}/error"))
        .send()
        .await
        .expect("request gagal");

    let status = resp.status();
    let galat: Galat = resp.json().await.unwrap_or(Galat {
        error: String::from("tidak bisa membaca body"),
    });
    println!("error      : status {status} -> {}", galat.error);

    // 3. Request dengan body JSON (endpoint-nya tidak ada, jadi hanya contoh).
    let _contoh = serde_json::to_string(&Ping {
        dari: String::from("lab"),
    })
    .expect("serialize gagal");
}
