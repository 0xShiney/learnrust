//! # Lesson 14.04 — Menguji API tanpa membuka port
//!
//! **Difficulty:** Lanjutan · **Fase:** 14-web-development
//! **Konsep:** `tower::ServiceExt::oneshot`, test request/response, `#[tokio::test]`
//! **Prasyarat:** `axum2`, `08-testing-and-debugging`
//! **Jalankan:** `cargo test --example axum4`
//! **Hasil belajar:** kamu bisa menulis test API yang cepat, deterministik, dan
//! tidak bentrok port — tanpa menjalankan server.
//!
//! ## Penjelasan
//!
//! `Router` di Axum adalah `tower::Service`. Artinya kamu bisa mengirim request
//! **langsung** ke router memakai `oneshot`:
//!
//! ```text
//! let response = app.clone()
//!     .oneshot(Request::builder().uri("/tugas").body(Body::empty())?)
//!     .await?;
//! assert_eq!(response.status(), StatusCode::OK);
//! ```
//!
//! Keuntungan dibanding test yang membuka port:
//!
//! - tidak ada race pada port,
//! - tidak butuh jaringan,
//! - jauh lebih cepat,
//! - bisa menguji status, header, dan body secara langsung.
//!
//! Body perlu dibaca dengan `axum::body::to_bytes(response.into_body(), limit)`.
//!
//! Untuk menguji `POST` dengan JSON, sertakan header `content-type:
//! application/json` — tanpa itu Axum membalas 415.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! $ cargo test --example axum4
//! running 4 tests
//! test tests::buat_tugas_baru ... ok
//! test tests::daftar_awal_kosong ... ok
//! test tests::judul_kosong_ditolak ... ok
//! test tests::tidak_ditemukan_404 ... ok
//! ```
//!
//! Urutan bisa berbeda karena test berjalan paralel.
//!
//! ## Eksperimen
//!
//! 1. Ubah test validasi agar mengharapkan 400, bukan 422, dan lihat kegagalan
//!    dengan pesan yang menunjukkan status sebenarnya.
//! 2. Tambahkan test yang mengirim JSON tidak valid (`"{oops"`) dan harapkan 400
//!    (Axum membalas 400 untuk body JSON rusak).
//! 3. Tambahkan assert pada header `content-type` response.
//!
//! ## Latihan
//!
//! Buat test alur lengkap: POST membuat tugas → GET daftar memuat 1 item →
//! PUT mengubah `selesai` → DELETE → GET mengembalikan 404. Semua dalam satu
//! test dengan router yang sama.
//!
//! ## Kesalahan umum
//!
//! Lupa `app.clone()` pada `oneshot`, padahal `oneshot` mengonsumsi service.
//! Error yang muncul: "use of moved value: `app`". Kloning router murah (hanya
//! `Arc` di dalam), jadi aman dipakai di setiap test.

use axum::{Router, extract::State, http::StatusCode, response::IntoResponse, routing::get};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct App {
    tugas: Arc<Mutex<Vec<String>>>,
}

fn router(app: App) -> Router {
    Router::new()
        .route("/tugas", get(daftar).post(buat))
        .with_state(app)
}

async fn daftar(State(app): State<App>) -> impl IntoResponse {
    let tugas = app.tugas.lock().expect("lock rusak").clone();
    (
        StatusCode::OK,
        axum::Json(serde_json::json!({ "tugas": tugas })),
    )
}

async fn buat(
    State(app): State<App>,
    axum::Json(body): axum::Json<serde_json::Value>,
) -> impl IntoResponse {
    let judul = body
        .get("judul")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if judul.is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            axum::Json(serde_json::json!({ "error": "judul kosong" })),
        );
    }

    app.tugas.lock().expect("lock rusak").push(judul);
    (
        StatusCode::CREATED,
        axum::Json(serde_json::json!({ "ok": true })),
    )
}

fn main() {
    println!("jalankan `cargo test --example axum4` untuk 4 test API");
    // Router dibuat di sini agar tipe hasil `router` tetap terpakai saat
    // dijalankan tanpa `cfg(test)`.
    let _ = router(App::default());
}

#[cfg(test)]
mod tests {
    use super::*;
    // Import khusus test: `oneshot` mengonsumsi service, bukan menjalankannya.
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    async fn body_json(resp: axum::response::Response) -> serde_json::Value {
        let bytes = to_bytes(resp.into_body(), 64 * 1024).await.expect("body");
        serde_json::from_slice(&bytes).expect("json")
    }

    #[tokio::test]
    async fn daftar_awal_kosong() {
        let app = router(App::default());
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/tugas")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(resp.status(), StatusCode::OK);
        let json = body_json(resp).await;
        assert_eq!(json["tugas"].as_array().unwrap().len(), 0);
    }

    #[tokio::test]
    async fn buat_tugas_baru() {
        let app = router(App::default());
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/tugas")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"judul":"belajar axum"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(resp.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn judul_kosong_ditolak() {
        let app = router(App::default());
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/tugas")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"judul":"   "}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "judul kosong");
    }

    #[tokio::test]
    async fn tidak_ditemukan_404() {
        let app = router(App::default());
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/tidak-ada")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }
}
