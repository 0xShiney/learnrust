//! # Lesson 14.03 — State, middleware, konfigurasi, graceful shutdown
//!
//! **Difficulty:** Lanjutan · **Fase:** 14-web-development
//! **Konsep:** `State`, `tower_http::trace`, konfigurasi env, shutdown rapi
//! **Prasyarat:** `axum2`
//! **Jalankan:** `cargo run --example axum3`
//! **Dengan log:** `RUST_LOG=tower_http=debug,axum3=info cargo run --example axum3`
//! **Hasil belajar:** kamu bisa menambahkan observability ke API dan menutup
//! service tanpa memotong request yang sedang berjalan.
//!
//! ## Penjelasan
//!
//! **State**: data bersama yang diinjeksi ke semua handler. Bentuk yang umum:
//!
//! ```text
//! #[derive(Clone)]
//! struct AppState { db: PgPool, cfg: Config }
//! ```
//!
//! `State` harus `Clone` dan murah di-clone (biasanya berisi `Arc` atau pool).
//!
//! **Middleware** membungkus request/response. Untuk logging, `tower_http`
//! menyediakan `TraceLayer` yang memakai `tracing`:
//!
//! ```text
//! .layer(TraceLayer::new_for_http())
//! ```
//!
//! **Konfigurasi** dibaca dari environment (bukan hardcode): port, level log,
//! batas body. Dua belas faktor aplikasi: konfigurasi = environment.
//!
//! **Graceful shutdown**: berhenti menerima koneksi baru, selesaikan yang sedang
//! berjalan. `axum::serve(...).with_graceful_shutdown(signal)` melakukan ini untuk
//! kita. Contoh ini memakai `ctrl_c` atau timeout 20 detik sebagai sinyal.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! axum3 berjalan di http://127.0.0.1:3003 (max body 1048576 byte)
//! ```
//!
//! Dengan `RUST_LOG` aktif, setiap request menampilkan baris log berisi method,
//! path, status, dan durasi. Format persisnya bergantung versi `tower-http`.
//!
//! ## Eksperimen
//!
//! 1. Jalankan tanpa `RUST_LOG` lalu dengan `RUST_LOG=tower_http=debug`; amati
//!    perbedaan jumlah log.
//! 2. Tambahkan endpoint `GET /panic` yang `panic!` dan lihat status 500 yang
//!    diterima client (Axum menangkap panic per request).
//! 3. Ubah `MAX_BODY` lewat env menjadi 10 byte dan kirim body lebih besar; amati
//!    status 413.
//!
//! ## Latihan
//!
//! Tambahkan middleware kustom sederhana (fungsi `async fn` yang menerima
//! `Request`, memanggil `next.run(req).await`, lalu menambahkan header
//! `x-app-version`) memakai `axum::middleware::from_fn`.
//!
//! ## Kesalahan umum
//!
//! Menaruh koneksi database di `main` sebagai variabel lokal tanpa `Clone`/
//! `Arc`, lalu gagal memindahkannya ke handler. Gunakan `AppState` yang
//! `Clone` dan berisi `PgPool` (sudah `Clone` dan murah). Kesalahan lain: memakai
//! `State<T>` pada router yang tidak di-`with_state`, yang menghasilkan error
//! compile "missing state".

use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
struct AppState {
    versi: &'static str,
    jumlah_request: Arc<AtomicU64>,
    max_body: usize,
}

#[derive(Serialize)]
struct Info {
    versi: &'static str,
    jumlah_request: u64,
    max_body: usize,
}

#[derive(Serialize)]
struct Statistik {
    jumlah_request: u64,
}

async fn info(State(state): State<AppState>) -> Json<Info> {
    let jumlah = state.jumlah_request.fetch_add(1, Ordering::Relaxed) + 1;
    Json(Info {
        versi: state.versi,
        jumlah_request: jumlah,
        max_body: state.max_body,
    })
}

async fn statistik(State(state): State<AppState>) -> Json<Statistik> {
    Json(Statistik {
        jumlah_request: state.jumlah_request.load(Ordering::Relaxed),
    })
}

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    // 1. Konfigurasi dari environment, dengan default yang aman.
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let max_body: usize = std::env::var("MAX_BODY")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1_048_576);
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3003);

    // 2. State dibagi ke semua handler (Clone murah karena berisi Arc).
    let state = AppState {
        versi: env!("CARGO_PKG_VERSION"),
        jumlah_request: Arc::new(AtomicU64::new(0)),
        max_body,
    };

    // 3. Router + middleware logging.
    let app = Router::new()
        .route("/", get(info))
        .route("/statistik", get(statistik))
        .route("/health", get(health))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(axum::extract::DefaultBodyLimit::max(max_body));

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .expect("bind gagal");
    println!("axum3 berjalan di http://127.0.0.1:{port} (max body {max_body} byte)");
    tracing::info!(port, max_body, "server siap");

    // 4. Graceful shutdown: Ctrl+C atau timeout 20 detik.
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => tracing::info!("menerima Ctrl+C"),
                _ = tokio::time::sleep(Duration::from_secs(20)) => {
                    tracing::info!("batas waktu demo tercapai")
                }
            }
        })
        .await
        .expect("server gagal");

    println!("server berhenti dengan rapi");
}
