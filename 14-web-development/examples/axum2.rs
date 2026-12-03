//! # Lesson 14.02 — CRUD lengkap dengan validasi dan error konsisten
//!
//! **Difficulty:** Lanjutan · **Fase:** 14-web-development
//! **Konsep:** CRUD REST, `Arc<RwLock<...>>` sebagai penyimpanan, validasi, error type
//! **Prasyarat:** `axum1`
//! **Jalankan:** `cargo run --example axum2`
//! **Hasil belajar:** kamu bisa membangun API CRUD dengan satu bentuk error,
//! validasi terpusat, dan status code yang benar.
//!
//! ## Penjelasan
//!
//! Endpoint (resource `tugas`):
//!
//! | Method | Path | Sukses | Gagal |
//! | --- | --- | --- | --- |
//! | GET | `/tugas` | 200 daftar | — |
//! | GET | `/tugas/{id}` | 200 satu item | 404 |
//! | POST | `/tugas` | 201 + item baru | 422 validasi |
//! | PUT | `/tugas/{id}` | 200 item | 404 / 422 |
//! | DELETE | `/tugas/{id}` | 204 | 404 |
//!
//! Penyimpanan contoh memakai `Arc<RwLock<HashMap<u64, Tugas>>>` (in-memory) agar
//! bisa dijalankan tanpa database. Di produksi, ganti dengan repository `sqlx`
//! (fase 13) — bentuk handler tidak perlu berubah banyak.
//!
//! Kunci desain: **satu tipe error** untuk semua kegagalan API.
//!
//! ```text
//! pub enum ApiError { Validasi(String), TidakDitemukan, Internal(String) }
//! ```
//!
//! Dengan implementasi `IntoResponse`, handler cukup mengembalikan
//! `Result<Json<T>, ApiError>` dan status code + body konsisten otomatis.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! axum2 berjalan di http://127.0.0.1:3002
//! ```
//!
//! Contoh interaksi:
//!
//! ```text
//! $ curl -s localhost:3002/tugas
//! []
//! $ curl -s -X POST localhost:3002/tugas -H 'content-type: application/json' \
//!     -d '{"judul":"belajar axum"}'
//! {"id":1,"judul":"belajar axum","selesai":false}
//! $ curl -s localhost:3002/tugas/1
//! {"id":1,"judul":"belajar axum","selesai":false}
//! $ curl -s -X PUT localhost:3002/tugas/1 -H 'content-type: application/json' \
//!     -d '{"judul":"belajar axum","selesai":true}'
//! {"id":1,"judul":"belajar axum","selesai":true}
//! $ curl -s -o /dev/null -w '%{http_code}\n' -X DELETE localhost:3002/tugas/1
//! 204
//! $ curl -s localhost:3002/tugas/99
//! {"error":{"kode":"tidak_ditemukan","pesan":"tugas 99 tidak ada"}}
//! $ curl -s -X POST localhost:3002/tugas -H 'content-type: application/json' -d '{"judul":"   "}'
//! {"error":{"kode":"validasi","pesan":"judul tidak boleh kosong"}}
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan filter `GET /tugas?selesai=true` yang hanya mengembalikan tugas
//!    selesai (gunakan `Query<Filter>`).
//! 2. Ubah `ApiError::Internal` agar mencatat error asli dengan `tracing::error!`
//!    tetapi **tidak** mengirimkannya ke client.
//! 3. Tambahkan aturan validasi: judul maksimal 100 karakter → 422.
//!
//! ## Latihan
//!
//! Tambahkan endpoint `PATCH /tugas/{id}` yang hanya mengubah field yang dikirim
//! (`Option<...>` pada struct body), dan pastikan `PUT` tetap memerlukan body
//! lengkap.
//!
//! ## Kesalahan umum
//!
//! Mengembalikan `500` untuk semua error atau sebaliknya `200` dengan
//! `{"error": ...}`. Client (dan monitoring) bergantung pada status code. Petakan
//! error domain ke status: validasi → 422, tidak ditemukan → 404, konflik → 409,
//! lainnya → 500.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::Duration;

type Penyimpanan = Arc<RwLock<HashMap<u64, Tugas>>>;
type Hasil<T> = Result<T, ApiError>;

#[derive(Debug, Clone, Serialize)]
struct Tugas {
    id: u64,
    judul: String,
    selesai: bool,
}

#[derive(Debug, Deserialize)]
struct TugasBaru {
    judul: String,
}

#[derive(Debug, Deserialize)]
struct TugasUpdate {
    judul: String,
    selesai: bool,
}

/// Satu error type untuk seluruh API.
#[derive(Debug)]
enum ApiError {
    Validasi(String),
    TidakDitemukan(u64),
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, kode, pesan) = match self {
            ApiError::Validasi(p) => (StatusCode::UNPROCESSABLE_ENTITY, "validasi", p),
            ApiError::TidakDitemukan(id) => (
                StatusCode::NOT_FOUND,
                "tidak_ditemukan",
                format!("tugas {id} tidak ada"),
            ),
            // Detail internal dicatat di server, tapi tidak dikirim ke client.
            ApiError::Internal(pesan) => {
                eprintln!("kesalahan internal: {pesan}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    String::from("terjadi kesalahan pada server"),
                )
            }
        };

        let body = serde_json::json!({
            "error": { "kode": kode, "pesan": pesan }
        });
        (status, Json(body)).into_response()
    }
}

/// Validasi di satu tempat, dipakai semua handler.
fn validasi_judul(judul: &str) -> Hasil<()> {
    if judul.trim().is_empty() {
        return Err(ApiError::Validasi(String::from("judul tidak boleh kosong")));
    }
    if judul.chars().count() > 100 {
        return Err(ApiError::Validasi(String::from(
            "judul maksimal 100 karakter",
        )));
    }
    Ok(())
}

async fn daftar(State(db): State<Penyimpanan>) -> Json<Vec<Tugas>> {
    let map = db.read().expect("lock rusak");
    let mut hasil: Vec<Tugas> = map.values().cloned().collect();
    hasil.sort_by_key(|t| t.id);
    Json(hasil)
}

async fn ambil(State(db): State<Penyimpanan>, Path(id): Path<u64>) -> Hasil<Json<Tugas>> {
    // Poisoned lock berarti ada panic di thread lain: laporkan sebagai 500
    // tanpa membocorkan detailnya ke client.
    let map = db
        .read()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    map.get(&id)
        .cloned()
        .map(Json)
        .ok_or(ApiError::TidakDitemukan(id))
}

async fn buat(
    State(db): State<Penyimpanan>,
    Json(body): Json<TugasBaru>,
) -> Hasil<(StatusCode, Json<Tugas>)> {
    validasi_judul(&body.judul)?;

    let mut map = db.write().expect("lock rusak");
    let id = map.keys().max().copied().unwrap_or(0) + 1;
    let tugas = Tugas {
        id,
        judul: body.judul.trim().to_string(),
        selesai: false,
    };
    map.insert(id, tugas.clone());
    Ok((StatusCode::CREATED, Json(tugas)))
}

async fn ubah(
    State(db): State<Penyimpanan>,
    Path(id): Path<u64>,
    Json(body): Json<TugasUpdate>,
) -> Hasil<Json<Tugas>> {
    validasi_judul(&body.judul)?;

    let mut map = db.write().expect("lock rusak");
    let tugas = map.get_mut(&id).ok_or(ApiError::TidakDitemukan(id))?;
    tugas.judul = body.judul.trim().to_string();
    tugas.selesai = body.selesai;
    Ok(Json(tugas.clone()))
}

async fn hapus(State(db): State<Penyimpanan>, Path(id): Path<u64>) -> Hasil<StatusCode> {
    let mut map = db.write().expect("lock rusak");
    map.remove(&id)
        .map(|_| StatusCode::NO_CONTENT)
        .ok_or(ApiError::TidakDitemukan(id))
}

#[tokio::main]
async fn main() {
    let db: Penyimpanan = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new()
        .route("/tugas", get(daftar).post(buat))
        .route("/tugas/{id}", get(ambil).put(ubah).delete(hapus))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3002")
        .await
        .expect("port 3002 tidak bisa dipakai");
    println!("axum2 berjalan di http://127.0.0.1:3002");

    tokio::select! {
        hasil = axum::serve(listener, app) => {
            if let Err(e) = hasil {
                eprintln!("server error: {e}");
            }
        }
        _ = tokio::signal::ctrl_c() => println!("dihentikan oleh Ctrl+C"),
        _ = tokio::time::sleep(Duration::from_secs(20)) => println!("berhenti setelah 20 detik"),
    }
}
