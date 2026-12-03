//! # Lesson 12.05 — Server HTTP minimal dengan axum
//!
//! **Difficulty:** Menengah–Lanjutan · **Fase:** 12-networking
//! **Konsep:** routing, handler async, request/response, graceful shutdown
//! **Prasyarat:** `http_client1`
//! **Jalankan:** `cargo run --example http_server1`
//! **Butuh jaringan?** Tidak; server hanya di `127.0.0.1`.
//! **Hasil belajar:** kamu bisa menjalankan server HTTP lokal, mengujinya dengan
//! `curl`, dan mematikannya dengan rapi.
//!
//! ## Penjelasan
//!
//! Axum memetakan **path + method** ke fungsi handler `async`. Handler
//! mengembalikan tipe yang mengimplementasikan `IntoResponse` — `String`,
//! `Json<T>`, `(StatusCode, String)`, dan sebagainya.
//!
//! Contoh ini punya tiga endpoint:
//!
//! | Method + path | Balasan |
//! | --- | --- |
//! | `GET /` | teks sambutan |
//! | `GET /health` | `{"ok":true}` |
//! | `GET /halo/{nama}` | `{"pesan":"halo, <nama>!"}` |
//!
//! Server berhenti sendiri setelah ~20 detik supaya tidak menggantung saat
//! dijalankan di skrip. Untuk menghentikan lebih awal: `Ctrl+C`.
//!
//! ## Cara menguji (terminal kedua)
//!
//! ```bash
//! cargo run --example http_server1
//! # di terminal lain:
//! curl -s http://127.0.0.1:3000/
//! curl -s http://127.0.0.1:3000/health
//! curl -s http://127.0.0.1:3000/halo/budi
//! curl -i http://127.0.0.1:3000/tidak-ada
//! ```
//!
//! ## Output yang diharapkan
//!
//! ```text
//! server berjalan di http://127.0.0.1:3000
//! coba: curl -s http://127.0.0.1:3000/halo/budi
//! server berhenti setelah 20 detik
//! ```
//!
//! Permintaan dari `curl` **tidak** dicetak oleh contoh ini (log sengaja
//! dihilangkan). Pelajari middleware tracing di `14-web-development`.
//!
//! ## Eksperimen
//!
//! 1. Ubah port menjadi 8080 lewat variabel `PORT` (lihat kode) dan jalankan lagi.
//! 2. Tambahkan endpoint `GET /waktu` yang mengembalikan `Instant`/timestamp
//!    sebagai teks.
//! 3. Hapus batas 20 detik dan ganti dengan `tokio::signal::ctrl_c()` untuk
//!    shutdown manual.
//!
//! ## Latihan
//!
//! Tambahkan `POST /echo` yang menerima JSON `{"pesan":"..."}` dan mengembalikan
//! pesan yang sama dengan huruf kapital. Uji dengan
//! `curl -X POST -H 'content-type: application/json' -d '{"pesan":"halo"}' ...`.
//!
//! ## Kesalahan umum
//!
//! Menjalankan server tanpa `await` pada `axum::serve(...)`. Server langsung
//! berhenti karena future-nya tidak pernah di-poll. Selain itu, ingat bahwa
//! `127.0.0.1` tidak bisa diakses dari mesin/container lain — gunakan
//! `0.0.0.0` bila memang perlu (dengan pertimbangan keamanan).

use axum::{Json, Router, extract::Path, routing::get};
use serde_json::json;
use std::time::Duration;

async fn beranda() -> &'static str {
    "rust-learning-lab: server contoh berjalan.\n"
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "ok": true }))
}

/// Path parameter: `{nama}` di route menjadi argumen handler.
async fn halo(Path(nama): Path<String>) -> Json<serde_json::Value> {
    Json(json!({ "pesan": format!("halo, {nama}!") }))
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    let app = Router::new()
        .route("/", get(beranda))
        .route("/health", get(health))
        .route("/halo/{nama}", get(halo));

    let alamat = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&alamat)
        .await
        .expect("bind gagal");
    println!("server berjalan di http://{alamat}");
    println!("coba: curl -s http://{alamat}/halo/budi");

    // Hentikan otomatis setelah 20 detik agar contoh tidak menggantung.
    let server = axum::serve(listener, app);
    let batas = tokio::time::sleep(Duration::from_secs(20));

    tokio::select! {
        hasil = server => {
            if let Err(e) = hasil {
                eprintln!("server error: {e}");
            }
        }
        _ = batas => {
            println!("server berhenti setelah 20 detik");
        }
    }
}
