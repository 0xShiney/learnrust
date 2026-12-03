//! Proyek 4 — JSON API client
//!
//! Mengambil JSON dari sebuah URL, lalu memetakan sebagian field ke struct Rust
//! dengan `serde`. Field yang mungkin tidak ada dibuat `Option` supaya client
//! tidak mudah rusak ketika API berubah. Lihat `projects/README.md`.
//!
//! ```bash
//! cargo run --bin json-api-client -- --url https://api.github.com/repos/rust-lang/rust
//! ```
//!
//! **Butuh internet.** Bila jaringan tidak tersedia, program melaporkan error
//! dengan jelas (bukan panic).

use clap::Parser;
use serde::Deserialize;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "json-api-client", about = "Ambil dan ringkas JSON dari URL")]
struct Args {
    /// URL yang diambil (JSON)
    #[arg(
        long,
        default_value = "https://api.github.com/repos/rust-lang/rust",
        env = "API_URL"
    )]
    url: String,
    /// Batas waktu request dalam milidetik
    #[arg(long, default_value_t = 8000)]
    timeout_ms: u64,
    /// Tampilkan body mentah (dipotong)
    #[arg(long)]
    mentah: bool,
}

/// Struct minimal: hanya field yang kita butuhkan, semuanya opsional.
#[derive(Debug, Deserialize)]
struct RingkasanRepo {
    full_name: Option<String>,
    description: Option<String>,
    language: Option<String>,
    stargazers_count: Option<u64>,
    #[serde(default)]
    topics: Vec<String>,
}

fn tampilkan(repo: &RingkasanRepo) {
    println!(
        "repo        : {}",
        repo.full_name.as_deref().unwrap_or("(tidak ada)")
    );
    println!(
        "deskripsi   : {}",
        repo.description.as_deref().unwrap_or("(tidak ada)")
    );
    println!(
        "bahasa      : {}",
        repo.language.as_deref().unwrap_or("(tidak ada)")
    );
    match repo.stargazers_count {
        Some(n) => println!("bintang     : {n}"),
        None => println!("bintang     : (tidak ada)"),
    }
    if repo.topics.is_empty() {
        println!("topik       : (kosong)");
    } else {
        println!("topik       : {}", repo.topics.join(", "));
    }
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let args = Args::parse();

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_millis(args.timeout_ms))
        // GitHub mewajibkan User-Agent.
        .user_agent("rust-learning-lab/0.1")
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: gagal membuat client: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };

    let resp = match client.get(&args.url).send().await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: request gagal ({}): {e}", args.url);
            eprintln!("       periksa koneksi internet atau URL.");
            return std::process::ExitCode::FAILURE;
        }
    };

    let status = resp.status();
    println!("url         : {}", args.url);
    println!("status      : {status}");

    let body = match resp.text().await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: gagal membaca body: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    println!("ukuran body : {} byte", body.len());

    if !status.is_success() {
        eprintln!("error: server membalas {status}");
        let potong: String = body.chars().take(300).collect();
        eprintln!("body        : {potong}");
        return std::process::ExitCode::FAILURE;
    }

    if args.mentah {
        let potong: String = body.chars().take(600).collect();
        println!("mentah      : {potong}");
    }

    match serde_json::from_str::<RingkasanRepo>(&body) {
        Ok(repo) => {
            tampilkan(&repo);
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: JSON tidak sesuai bentuk yang diharapkan: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_hilang_menjadi_none() {
        // API bisa menghilangkan field kapan saja; client harus tetap jalan.
        let repo: RingkasanRepo = serde_json::from_str(r#"{"full_name":"a/b"}"#).expect("json");

        assert_eq!(repo.full_name.as_deref(), Some("a/b"));
        assert!(repo.stargazers_count.is_none());
        assert!(repo.topics.is_empty());
    }

    #[test]
    fn tipe_salah_ditolak() {
        let hasil = serde_json::from_str::<RingkasanRepo>(
            r#"{"full_name":"a/b","stargazers_count":"banyak"}"#,
        );
        assert!(hasil.is_err());
    }
}
