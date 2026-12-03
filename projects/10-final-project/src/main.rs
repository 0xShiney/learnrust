//! Proyek 10 — TaskHub (proyek akhir)
//!
//! REST API "taskhub" yang menyimpan data ke berkas JSON: CRUD tugas dengan tag,
//! pencarian, filter, statistik, dan persistensi antar-restart. Menggabungkan
//! serde, Axum, error konsisten, state bersama, dan test tanpa port.
//! Lihat `projects/README.md`.
//!
//! ```bash
//! cargo run --bin taskhub -- --file /tmp/taskhub.json --port 8090 --detik 5
//! curl -s -X POST localhost:8090/tugas -H 'content-type: application/json' \
//!      -d '{"judul":"selesai proyek","tag":["rust","api"]}'
//! curl -s "localhost:8090/tugas?tag=rust&cari=proyek"
//! curl -s localhost:8090/statistik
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
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(
    name = "taskhub",
    about = "TaskHub: REST API tugas dengan penyimpanan JSON"
)]
struct Args {
    /// Berkas penyimpanan
    #[arg(long, default_value = "taskhub.json")]
    file: PathBuf,
    /// Port HTTP
    #[arg(long, default_value_t = 8090, env = "PORT")]
    port: u16,
    /// Berhenti otomatis setelah sekian detik
    #[arg(long, default_value_t = 60)]
    detik: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Tugas {
    id: u64,
    judul: String,
    #[serde(default)]
    tag: Vec<String>,
    #[serde(default)]
    selesai: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Gudang {
    #[serde(default)]
    tugas: Vec<Tugas>,
    #[serde(default)]
    id_berikut: u64,
}

type Db = Arc<RwLock<Gudang>>;

#[derive(Debug, Deserialize)]
struct TugasBaru {
    judul: String,
    #[serde(default)]
    tag: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct UbahStatus {
    selesai: bool,
}

#[derive(Debug, Default, Deserialize)]
struct Filter {
    tag: Option<String>,
    cari: Option<String>,
    selesai: Option<bool>,
}

#[derive(Debug, Serialize)]
struct Statistik {
    total: usize,
    selesai: usize,
    belum: usize,
    tag: Vec<(String, usize)>,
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
        (
            status,
            Json(serde_json::json!({ "error": { "kode": kode, "pesan": pesan } })),
        )
            .into_response()
    }
}

impl Gudang {
    fn muat(path: &PathBuf) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(teks) => serde_json::from_str(&teks)
                .map_err(|e| format!("berkas {} rusak: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("gagal membaca {}: {e}", path.display())),
        }
    }

    fn simpan(&self, path: &PathBuf) -> Result<(), String> {
        let teks = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, teks).map_err(|e| format!("gagal menulis {}: {e}", path.display()))
    }

    fn tambah(&mut self, judul: &str, tag: Vec<String>) -> Tugas {
        self.id_berikut += 1;
        let tugas = Tugas {
            id: self.id_berikut,
            judul: judul.trim().to_string(),
            tag: tag
                .into_iter()
                .map(|t| t.trim().to_lowercase())
                .filter(|t| !t.is_empty())
                .collect(),
            selesai: false,
        };
        self.tugas.push(tugas.clone());
        tugas
    }

    fn cari(&self, filter: &Filter) -> Vec<Tugas> {
        let pola = filter.cari.as_ref().map(|s| s.to_lowercase());
        let mut hasil: Vec<Tugas> = self
            .tugas
            .iter()
            .filter(|t| filter.selesai.is_none_or(|s| t.selesai == s))
            .filter(|t| {
                filter
                    .tag
                    .as_ref()
                    .is_none_or(|tag| t.tag.iter().any(|x| x == &tag.to_lowercase()))
            })
            .filter(|t| {
                pola.as_ref()
                    .is_none_or(|p| t.judul.to_lowercase().contains(p))
            })
            .cloned()
            .collect();
        hasil.sort_by_key(|t| t.id);
        hasil
    }

    fn statistik(&self) -> Statistik {
        let selesai = self.tugas.iter().filter(|t| t.selesai).count();
        let mut peta: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for t in &self.tugas {
            for tag in &t.tag {
                *peta.entry(tag.as_str()).or_insert(0) += 1;
            }
        }
        let mut tag: Vec<(String, usize)> =
            peta.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        tag.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        Statistik {
            total: self.tugas.len(),
            selesai,
            belum: self.tugas.len() - selesai,
            tag,
        }
    }
}

fn validasi(judul: &str) -> Result<(), ApiError> {
    let n = judul.trim().chars().count();
    if n == 0 {
        return Err(ApiError::Validasi(String::from("judul tidak boleh kosong")));
    }
    if n > 120 {
        return Err(ApiError::Validasi(String::from(
            "judul maksimal 120 karakter",
        )));
    }
    Ok(())
}

async fn daftar(
    State(db): State<Db>,
    Query(filter): Query<Filter>,
) -> Result<Json<Vec<Tugas>>, ApiError> {
    let gudang = db
        .read()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    Ok(Json(gudang.cari(&filter)))
}

async fn buat(
    State(db): State<Db>,
    Json(body): Json<TugasBaru>,
) -> Result<(StatusCode, Json<Tugas>), ApiError> {
    validasi(&body.judul)?;
    let mut gudang = db
        .write()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    let tugas = gudang.tambah(&body.judul, body.tag);
    Ok((StatusCode::CREATED, Json(tugas)))
}

async fn ubah(
    State(db): State<Db>,
    Path(id): Path<u64>,
    Json(body): Json<UbahStatus>,
) -> Result<Json<Tugas>, ApiError> {
    let mut gudang = db
        .write()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    let tugas = gudang
        .tugas
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or(ApiError::TidakDitemukan(id))?;
    tugas.selesai = body.selesai;
    Ok(Json(tugas.clone()))
}

async fn hapus(State(db): State<Db>, Path(id): Path<u64>) -> Result<StatusCode, ApiError> {
    let mut gudang = db
        .write()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    let sebelum = gudang.tugas.len();
    gudang.tugas.retain(|t| t.id != id);
    if gudang.tugas.len() == sebelum {
        return Err(ApiError::TidakDitemukan(id));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn statistik(State(db): State<Db>) -> Result<Json<Statistik>, ApiError> {
    let gudang = db
        .read()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    Ok(Json(gudang.statistik()))
}

async fn ambil(State(db): State<Db>, Path(id): Path<u64>) -> Result<Json<Tugas>, ApiError> {
    let gudang = db
        .read()
        .map_err(|_| ApiError::Internal(String::from("lock rusak")))?;
    gudang
        .tugas
        .iter()
        .find(|t| t.id == id)
        .cloned()
        .map(Json)
        .ok_or(ApiError::TidakDitemukan(id))
}

fn router(db: Db) -> Router {
    Router::new()
        .route("/tugas", get(daftar).post(buat))
        .route("/tugas/{id}", get(ambil).put(ubah).delete(hapus))
        .route("/statistik", get(statistik))
        .with_state(db)
        .layer(TraceLayer::new_for_http())
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let args = Args::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let gudang = match Gudang::muat(&args.file) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("error: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    println!(
        "taskhub: {} tugas dimuat dari {}",
        gudang.tugas.len(),
        args.file.display()
    );

    let db: Db = Arc::new(RwLock::new(gudang));

    let listener = match tokio::net::TcpListener::bind(("127.0.0.1", args.port)).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: tidak bisa bind port {}: {e}", args.port);
            return std::process::ExitCode::FAILURE;
        }
    };
    println!("taskhub berjalan di http://127.0.0.1:{}", args.port);

    axum::serve(listener, router(Arc::clone(&db)))
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = tokio::time::sleep(std::time::Duration::from_secs(args.detik)) => {}
            }
        })
        .await
        .unwrap_or_else(|e| eprintln!("server error: {e}"));

    // Persistensi terakhir: tulis ulang seluruh gudang saat server berhenti.
    let hasil = {
        let gudang = match db.read() {
            Ok(g) => g,
            Err(poison) => poison.into_inner(),
        };
        gudang.simpan(&args.file)
    };
    match hasil {
        Ok(()) => {
            println!("tersimpan di {}", args.file.display());
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    fn db() -> Db {
        Arc::new(RwLock::new(Gudang::default()))
    }

    #[test]
    fn filter_tag_dan_pencarian() {
        let mut g = Gudang::default();
        g.tambah("belajar rust", vec![String::from("rust")]);
        g.tambah("belajar sql", vec![String::from("db")]);

        let f = Filter {
            tag: Some(String::from("rust")),
            ..Filter::default()
        };
        assert_eq!(g.cari(&f).len(), 1);

        let f = Filter {
            cari: Some(String::from("SQL")),
            ..Filter::default()
        };
        assert_eq!(g.cari(&f)[0].judul, "belajar sql");
    }

    #[test]
    fn simpan_dan_muat_ulang() {
        let path = std::env::temp_dir().join(format!("taskhub-{}.json", std::process::id()));
        let mut g = Gudang::default();
        g.tambah("tugas satu", vec![]);
        g.simpan(&path).expect("simpan");

        let lagi = Gudang::muat(&path).expect("muat");
        assert_eq!(lagi.tugas.len(), 1);
        assert_eq!(lagi.id_berikut, 1);
        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn alur_http() {
        let app = router(db());
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/tugas")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"judul":"proyek akhir","tag":["rust"]}"#))
                    .expect("request"),
            )
            .await
            .expect("post");
        assert_eq!(resp.status(), StatusCode::CREATED);

        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/statistik")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("get");
        let bytes = to_bytes(resp.into_body(), 4096).await.expect("body");
        let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(json["total"], 1);
        assert_eq!(json["belum"], 1);
    }
}
