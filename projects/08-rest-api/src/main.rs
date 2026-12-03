//! Proyek 8 — REST API
//!
//! REST API `tugas` dengan Axum: CRUD lengkap, validasi, error konsisten,
//! middleware log, dan test tanpa membuka port. Data disimpan in-memory
//! (ganti dengan `sqlx` pada proyek 9). Lihat `projects/README.md`.
//!
//! ```bash
//! cargo run --bin rest-api                 # http://127.0.0.1:8080
//! PORT=9000 cargo run --bin rest-api
//!
//! curl -s localhost:8080/tugas
//! curl -s -X POST localhost:8080/tugas -H 'content-type: application/json' -d '{"judul":"belajar"}'
//! ```

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(name = "rest-api", about = "REST API tugas dengan Axum")]
struct Args {
    /// Port server
    #[arg(long, default_value_t = 8080, env = "PORT")]
    port: u16,
    /// Jangan berhenti setelah sekian detik (mode server biasa)
    #[arg(long, default_value_t = 60)]
    detik: u64,
}

type Db = Arc<RwLock<HashMap<u64, Tugas>>>;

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

#[derive(Debug, Deserialize)]
struct Filter {
    selesai: Option<bool>,
}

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
            ApiError::Internal(p) => {
                tracing::error!(detail = %p, "kesalahan internal");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    String::from("terjadi kesalahan pada server"),
                )
            }
        };
        let body = serde_json::json!({ "error": { "kode": kode, "pesan": pesan } });
        (status, Json(body)).into_response()
    }
}

fn validasi_judul(judul: &str) -> Result<(), ApiError> {
    let panjang = judul.trim().chars().count();
    if panjang == 0 {
        return Err(ApiError::Validasi(String::from("judul tidak boleh kosong")));
    }
    if panjang > 100 {
        return Err(ApiError::Validasi(String::from(
            "judul maksimal 100 karakter",
        )));
    }
    Ok(())
}

async fn daftar(
    State(db): State<Db>,
    Query(filter): Query<Filter>,
) -> Result<Json<Vec<Tugas>>, ApiError> {
    let map = db
        .read()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    let mut hasil: Vec<Tugas> = map
        .values()
        .filter(|t| filter.selesai.is_none_or(|s| t.selesai == s))
        .cloned()
        .collect();
    hasil.sort_by_key(|t| t.id);
    Ok(Json(hasil))
}

async fn ambil(State(db): State<Db>, Path(id): Path<u64>) -> Result<Json<Tugas>, ApiError> {
    let map = db
        .read()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    map.get(&id)
        .cloned()
        .map(Json)
        .ok_or(ApiError::TidakDitemukan(id))
}

async fn buat(
    State(db): State<Db>,
    Json(body): Json<TugasBaru>,
) -> Result<(StatusCode, Json<Tugas>), ApiError> {
    validasi_judul(&body.judul)?;
    let mut map = db
        .write()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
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
    State(db): State<Db>,
    Path(id): Path<u64>,
    Json(body): Json<TugasUpdate>,
) -> Result<Json<Tugas>, ApiError> {
    validasi_judul(&body.judul)?;
    let mut map = db
        .write()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    let tugas = map.get_mut(&id).ok_or(ApiError::TidakDitemukan(id))?;
    tugas.judul = body.judul.trim().to_string();
    tugas.selesai = body.selesai;
    Ok(Json(tugas.clone()))
}

async fn hapus(State(db): State<Db>, Path(id): Path<u64>) -> Result<StatusCode, ApiError> {
    let mut map = db
        .write()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    map.remove(&id)
        .map(|_| StatusCode::NO_CONTENT)
        .ok_or(ApiError::TidakDitemukan(id))
}

async fn health() -> &'static str {
    "ok"
}

/// Router dipisah agar bisa dipakai test tanpa jaringan.
fn router(db: Db) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/tugas", get(daftar).post(buat))
        .route("/tugas/{id}", get(ambil).put(ubah).delete(hapus))
        .with_state(db)
        .layer(TraceLayer::new_for_http())
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let args = Args::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,rest_api=debug")),
        )
        .init();

    let db: Db = Arc::new(RwLock::new(HashMap::new()));
    let app = router(db);

    let listener = match tokio::net::TcpListener::bind(("127.0.0.1", args.port)).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: tidak bisa bind port {}: {e}", args.port);
            return std::process::ExitCode::FAILURE;
        }
    };

    println!("rest-api berjalan di http://127.0.0.1:{}", args.port);
    println!("contoh: curl -s localhost:{}/tugas", args.port);

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => println!("dihentikan oleh Ctrl+C"),
                _ = tokio::time::sleep(std::time::Duration::from_secs(args.detik)) => {
                    println!("batas {} detik tercapai", args.detik)
                }
            }
        })
        .await
        .unwrap_or_else(|e| eprintln!("server error: {e}"));

    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    fn db_kosong() -> Db {
        Arc::new(RwLock::new(HashMap::new()))
    }

    async fn body_json(resp: Response) -> serde_json::Value {
        let bytes = to_bytes(resp.into_body(), 64 * 1024).await.expect("body");
        serde_json::from_slice(&bytes).expect("json")
    }

    fn permintaan(method: &str, uri: &str, body: &str) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request")
    }

    #[tokio::test]
    async fn alur_crud_lengkap() {
        let app = router(db_kosong());

        let resp = app
            .clone()
            .oneshot(permintaan("POST", "/tugas", r#"{"judul":"belajar"}"#))
            .await
            .expect("post");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let json = body_json(resp).await;
        assert_eq!(json["id"], 1);
        assert_eq!(json["selesai"], false);

        let resp = app
            .clone()
            .oneshot(permintaan(
                "PUT",
                "/tugas/1",
                r#"{"judul":"belajar","selesai":true}"#,
            ))
            .await
            .expect("put");
        assert_eq!(resp.status(), StatusCode::OK);

        let resp = app
            .clone()
            .oneshot(permintaan("GET", "/tugas/1", ""))
            .await
            .expect("get");
        let json = body_json(resp).await;
        assert_eq!(json["selesai"], true);

        let resp = app
            .clone()
            .oneshot(permintaan("DELETE", "/tugas/1", ""))
            .await
            .expect("delete");
        assert_eq!(resp.status(), StatusCode::NO_CONTENT);

        let resp = app
            .oneshot(permintaan("GET", "/tugas/1", ""))
            .await
            .expect("get 404");
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn validasi_menolak_judul_kosong() {
        let app = router(db_kosong());
        let resp = app
            .oneshot(permintaan("POST", "/tugas", r#"{"judul":"   "}"#))
            .await
            .expect("post");
        assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let json = body_json(resp).await;
        assert_eq!(json["error"]["kode"], "validasi");
    }
}
