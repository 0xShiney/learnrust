//! Proyek 9 — PostgreSQL CRUD
//!
//! Aplikasi CLI di atas PostgreSQL memakai `sqlx` (query runtime, bukan makro,
//! agar bisa dikompilasi tanpa database). Skema dibuat otomatis saat pertama
//! dijalankan. Lihat `projects/README.md`.
//!
//! ```bash
//! export DATABASE_URL=postgres://lab:lab@localhost:5432/lab
//! cargo run --bin postgres-crud -- list
//! cargo run --bin postgres-crud -- tambah --judul "belajar sqlx" --pengguna ani@contoh.id
//! cargo run --bin postgres-crud -- selesai --id 1
//! cargo run --bin postgres-crud -- statistik
//! ```

use clap::{Parser, Subcommand};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "postgres-crud", about = "CRUD tugas di PostgreSQL")]
struct Args {
    #[command(subcommand)]
    perintah: Perintah,
}

#[derive(Subcommand, Debug)]
enum Perintah {
    /// Tampilkan semua tugas
    List,
    /// Tambah tugas untuk pengguna (dibuat otomatis bila belum ada)
    Tambah {
        #[arg(long)]
        judul: String,
        #[arg(long)]
        pengguna: String,
    },
    /// Tandai tugas selesai
    Selesai {
        #[arg(long)]
        id: i64,
    },
    /// Hapus tugas
    Hapus {
        #[arg(long)]
        id: i64,
    },
    /// Ringkasan jumlah tugas per status
    Statistik,
}

#[derive(Debug, sqlx::FromRow)]
struct BarisTugas {
    id: i64,
    judul: String,
    selesai: bool,
    pengguna: String,
}

const SKEMA: &str = r#"
CREATE TABLE IF NOT EXISTS pengguna (
    id    BIGSERIAL PRIMARY KEY,
    nama  TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE
);
CREATE TABLE IF NOT EXISTS tugas (
    id          BIGSERIAL PRIMARY KEY,
    pengguna_id BIGINT NOT NULL REFERENCES pengguna(id) ON DELETE CASCADE,
    judul       TEXT NOT NULL,
    selesai     BOOLEAN NOT NULL DEFAULT FALSE
);
"#;

async fn siapkan_pool() -> Result<PgPool, Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").map_err(|_| {
        String::from("DATABASE_URL belum diset (contoh: postgres://lab:lab@localhost:5432/lab)")
    })?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&url)
        .await?;

    // Skema idempoten: aman dijalankan berkali-kali.
    for pernyataan in SKEMA.split(';') {
        let sql = pernyataan.trim();
        if !sql.is_empty() {
            sqlx::query(sql).execute(&pool).await?;
        }
    }
    Ok(pool)
}

/// Mencari pengguna berdasarkan email; membuatnya bila belum ada.
async fn pengguna_id(pool: &PgPool, email: &str) -> Result<i64, sqlx::Error> {
    let nama = email.split('@').next().unwrap_or("pengguna");
    let baris: (i64,) = sqlx::query_as(
        r#"INSERT INTO pengguna (nama, email) VALUES ($1, $2)
           ON CONFLICT (email) DO UPDATE SET nama = pengguna.nama
           RETURNING id"#,
    )
    .bind(nama)
    .bind(email)
    .fetch_one(pool)
    .await?;
    Ok(baris.0)
}

async fn jalankan(pool: &PgPool, perintah: Perintah) -> Result<(), Box<dyn std::error::Error>> {
    match perintah {
        Perintah::List => {
            let baris: Vec<BarisTugas> = sqlx::query_as(
                r#"SELECT t.id, t.judul, t.selesai, p.email AS pengguna
                   FROM tugas t JOIN pengguna p ON p.id = t.pengguna_id
                   ORDER BY t.id"#,
            )
            .fetch_all(pool)
            .await?;

            if baris.is_empty() {
                println!("belum ada tugas");
            }
            for b in baris {
                let tanda = if b.selesai { "x" } else { " " };
                println!("[{tanda}] {:>3}  {:<30} {}", b.id, b.judul, b.pengguna);
            }
        }
        Perintah::Tambah { judul, pengguna } => {
            let judul = judul.trim();
            if judul.is_empty() {
                return Err("judul tidak boleh kosong".into());
            }
            let pid = pengguna_id(pool, &pengguna).await?;
            let baris: (i64,) = sqlx::query_as(
                "INSERT INTO tugas (pengguna_id, judul) VALUES ($1, $2) RETURNING id",
            )
            .bind(pid)
            .bind(judul)
            .fetch_one(pool)
            .await?;
            println!("tugas dibuat: id={}", baris.0);
        }
        Perintah::Selesai { id } => {
            let hasil = sqlx::query("UPDATE tugas SET selesai = TRUE WHERE id = $1")
                .bind(id)
                .execute(pool)
                .await?;
            if hasil.rows_affected() == 0 {
                println!("tugas {id} tidak ditemukan");
            } else {
                println!("tugas {id} ditandai selesai");
            }
        }
        Perintah::Hapus { id } => {
            let hasil = sqlx::query("DELETE FROM tugas WHERE id = $1")
                .bind(id)
                .execute(pool)
                .await?;
            if hasil.rows_affected() == 0 {
                println!("tugas {id} tidak ditemukan");
            } else {
                println!("tugas {id} dihapus");
            }
        }
        Perintah::Statistik => {
            let baris: (i64, i64, i64) = sqlx::query_as(
                r#"SELECT COUNT(*),
                          COUNT(*) FILTER (WHERE selesai),
                          COUNT(DISTINCT pengguna_id)
                   FROM tugas"#,
            )
            .fetch_one(pool)
            .await?;
            println!("total tugas   : {}", baris.0);
            println!("selesai       : {}", baris.1);
            println!("belum selesai : {}", baris.0 - baris.1);
            println!("pengguna aktif: {}", baris.2);
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let args = Args::parse();

    let pool = match siapkan_pool().await {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: tidak bisa terhubung ke database: {e}");
            eprintln!("jalankan dulu: docker compose -f 13-databases/docker-compose.yml up -d");
            return std::process::ExitCode::FAILURE;
        }
    };

    match jalankan(&pool, args.perintah).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
