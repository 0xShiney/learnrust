//! # Lesson 14.01 — Routing dan handler di Axum
//!
//! **Difficulty:** Lanjutan · **Fase:** 14-web-development
//! **Konsep:** `Router`, handler async, `Path`, `Query`, `Json`, `StatusCode`,
//! `IntoResponse`
//! **Prasyarat:** fase 12 (`http_client1`, `http_server1`)
//! **Jalankan:** `cargo run --example axum1`
//! **Hasil belajar:** kamu bisa membangun router dengan beberapa jenis ekstraktor
//! dan tahu bagaimana nilai kembalian handler menjadi response HTTP.
//!
//! ## Penjelasan
//!
//! Handler adalah fungsi `async` yang menerima **ekstraktor** sebagai argumen.
//! Ekstraktor membaca bagian request dan mengubahnya menjadi tipe Rust:
//!
//! | Ekstraktor | Membaca | Contoh |
//! | --- | --- | --- |
//! | `Path<String>` | segmen path `/halo/{nama}` | `halo/budi` → `"budi"` |
//! | `Query<Params>` | query string `?q=rust` | struct dengan field `q` |
//! | `Json<T>` | body JSON | struct `serde::Deserialize` |
//! | `State<T>` | state aplikasi | `Arc<AppState>` |
//! | `HeaderMap` | header | auth token |
//!
//! **Urutan ekstraktor penting**: hanya ekstraktor terakhir yang boleh mengonsumsi
//! body (`Json`, `String`, `Bytes`). Meletakkan `Json` bukan di akhir menghasilkan
//! error compile yang jelas.
//!
//! Nilai kembali handler harus mengimplementasikan `IntoResponse`: `&'static str`,
//! `String`, `Json<T>`, `(StatusCode, T)`, `Result<T, E>` (dengan `E:
//! IntoResponse`), dan sebagainya.
//!
//! Perhatikan sintaks path **Axum 0.8**: parameter ditulis `{nama}`, bukan `:nama`
//! seperti versi lama.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! axum1 berjalan di http://127.0.0.1:3001
//! berhenti setelah 20 detik (Ctrl+C untuk menghentikan lebih awal)
//! ```
//!
//! Contoh request (terminal lain):
//!
//! ```text
//! $ curl -s localhost:3001/
//! selamat datang di axum1
//! $ curl -s localhost:3001/halo/budi
//! {"pesan":"halo, budi!"}
//! $ curl -s "localhost:3001/cari?q=rust&limit=3"
//! {"q":"rust","limit":3,"hasil":["rust dasar","rust ownership","rust async"]}
//! $ curl -i localhost:3001/error
//! HTTP/1.1 400 Bad Request ... {"kode":"validasi","pesan":"parameter tidak valid"}
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan route `GET /jumlah/{a}/{b}` yang menjumlahkan dua angka dan
//!    mengembalikan 400 bila input bukan angka (petunjuk: `Path<(i32, i32)>`).
//! 2. Ubah `Query<Cari>` sehingga `limit` opsional (`Option<u32>`) dengan nilai
//!    default 10.
//! 3. Tambahkan handler yang mengembalikan `StatusCode::NO_CONTENT` dengan body
//!    kosong dan lihat hasil `curl -i`.
//!
//! ## Latihan
//!
//! Buat endpoint `POST /hitung` yang menerima JSON `{"angka": [1,2,3]}` dan
//! membalas `{"jumlah": 6, "rata": 2.0}`. Tangani array kosong dengan 422.
//!
//! ## Kesalahan umum
//!
//! Menulis path dengan sintaks lama `:nama`. Di Axum 0.8 hasilnya 404 (route
//! tidak cocok). Periksa dokumentasi versi yang kamu pakai. Kesalahan kedua:
//! lupa `.await` pada `serve(...)` sehingga server langsung berhenti.

use axum::{
    Json, Router,
    extract::{Path, Query},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Deserialize)]
struct Cari {
    q: String,
    limit: Option<u32>,
}

#[derive(Debug, Serialize)]
struct HasilCari {
    q: String,
    limit: u32,
    hasil: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Pesan {
    pesan: String,
}

#[derive(Debug, Serialize)]
struct Galat {
    kode: &'static str,
    pesan: String,
}

async fn beranda() -> &'static str {
    "selamat datang di axum1\n"
}

async fn halo(Path(nama): Path<String>) -> Json<Pesan> {
    Json(Pesan {
        pesan: format!("halo, {nama}!"),
    })
}

async fn cari(Query(c): Query<Cari>) -> Json<HasilCari> {
    let limit = c.limit.unwrap_or(10);
    // Data palsu: cukup untuk menunjukkan bentuk response.
    let hasil = (1..=limit)
        .map(|i| format!("{} #{i}", c.q))
        .collect::<Vec<_>>();
    Json(HasilCari {
        q: c.q,
        limit,
        hasil,
    })
}

/// Handler yang mengembalikan status non-2xx secara eksplisit.
async fn error() -> (StatusCode, Json<Galat>) {
    (
        StatusCode::BAD_REQUEST,
        Json(Galat {
            kode: "validasi",
            pesan: String::from("parameter tidak valid"),
        }),
    )
}

/// Handler yang menerima body JSON dan memvalidasinya.
#[derive(Debug, Deserialize)]
struct BuatTugas {
    judul: String,
}

async fn buat_tugas(
    Json(body): Json<BuatTugas>,
) -> Result<(StatusCode, Json<Pesan>), (StatusCode, Json<Galat>)> {
    if body.judul.trim().is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(Galat {
                kode: "validasi",
                pesan: String::from("judul tidak boleh kosong"),
            }),
        ));
    }
    Ok((
        StatusCode::CREATED,
        Json(Pesan {
            pesan: format!("tugas {:?} dibuat", body.judul),
        }),
    ))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(beranda))
        .route("/halo/{nama}", get(halo))
        .route("/cari", get(cari))
        .route("/error", get(error))
        .route("/tugas", axum::routing::post(buat_tugas));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
        .await
        .expect("port 3001 tidak bisa dipakai");
    println!("axum1 berjalan di http://127.0.0.1:3001");

    let server = axum::serve(listener, app);
    tokio::select! {
        hasil = server => {
            if let Err(e) = hasil {
                eprintln!("server error: {e}");
            }
        }
        _ = tokio::signal::ctrl_c() => {
            println!("dihentikan oleh Ctrl+C");
        }
        _ = tokio::time::sleep(Duration::from_secs(20)) => {
            println!("berhenti setelah 20 detik (Ctrl+C untuk menghentikan lebih awal)");
        }
    }
}
