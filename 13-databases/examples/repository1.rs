//! # Lesson 13.03 — Repository pattern, error mapping, migrasi
//!
//! **Difficulty:** Lanjutan · **Fase:** 13-databases
//! **Konsep:** memisahkan SQL dari logika, error domain, migrasi, test yang bisa dilewati
//! **Prasyarat:** `pool1`
//! **Jalankan:** `DATABASE_URL=postgres://lab:lab@localhost:5432/lab cargo run --example repository1`
//! **Hasil belajar:** kamu bisa menyusun lapisan data yang mudah diganti, dites,
//! dan dipakai dari handler web tanpa membocorkan tipe `sqlx`.
//!
//! ## Penjelasan
//!
//! Tanpa pemisahan, handler HTTP biasanya penuh SQL dan `sqlx::Error`. Itu
//! menyulitkan pengujian dan membuat perubahan skema menyebar ke mana-mana.
//!
//! **Repository** membungkus akses data:
//!
//! ```text
//! struct RepoPengguna { pool: PgPool }
//! impl RepoPengguna {
//!     async fn semua(&self) -> Result<Vec<Pengguna>, RepoError>;
//!     async fn tambah(&self, nama: &str, email: &str) -> Result<i64, RepoError>;
//! }
//! ```
//!
//! Keuntungan:
//!
//! 1. Lapisan atas hanya melihat `Pengguna` dan `RepoError` — bukan `sqlx`.
//! 2. Error database dipetakan ke error domain yang bermakna
//!    (`SudahAda`, `TidakDitemukan`, `Lain`).
//! 3. Mudah diganti implementasi (in-memory untuk test).
//!
//! **Migrasi**: di proyek nyata, skema dikelola dengan file SQL bernomor
//! (`sqlx migrate add`) dan dijalankan `sqlx migrate run`. Repo ini memakai
//! `sql/schema.sql` agar sederhana; pola pikirnya sama: skema adalah kode yang
//! versinya harus dilacak.
//!
//! Contoh ini juga memperlihatkan cara membuat test yang **melewati** dirinya bila
//! `DATABASE_URL` tidak ada, sehingga `cargo test` tetap hijau di mesin tanpa
//! database.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! repo: 2 pengguna, pertama = "Ana"
//! tambah: id=<id>
//! duplikat: error SudahAda
//! tidak ditemukan: None
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `RepoError::SudahAda` agar menyertakan email (`SudahAda { email }`) dan
//!    tampilkan di pesan.
//! 2. Tambahkan method `hapus(&self, id)` dan panggil dua kali; yang kedua harus
//!    mengembalikan `TidakDitemukan`.
//! 3. Ganti `RepoError` menjadi `anyhow::Error` dan pikirkan apa yang hilang:
//!    kamu tidak bisa lagi mencocokkan varian untuk memilih status HTTP.
//!
//! ## Latihan
//!
//! Tambahkan `async fn cari_email(&self, email: &str) -> Result<Option<Pengguna>, RepoError>`
//! dan gunakan di handler (bayangkan) untuk respons 404 vs 200.
//!
//! ## Kesalahan umum
//!
//! Mengembalikan `sqlx::Error` langsung dari repository. Akibatnya lapisan atas
//! harus tahu detail driver (mis. `Database(PgDatabaseError { code: "23505" })`)
//! untuk membedakan unique violation. Petakan sekali di repository.

use sqlx::postgres::PgPoolOptions;
use sqlx::{FromRow, PgPool};

#[derive(Debug, FromRow)]
struct Pengguna {
    id: i64,
    nama: String,
    email: String,
}

#[derive(Debug, thiserror::Error)]
enum RepoError {
    #[error("email sudah terdaftar")]
    SudahAda,
    #[error("data tidak ditemukan")]
    TidakDitemukan,
    #[error("database error: {0}")]
    Lain(#[from] sqlx::Error),
}

struct RepoPengguna {
    pool: PgPool,
}

impl RepoPengguna {
    fn baru(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn semua(&self) -> Result<Vec<Pengguna>, RepoError> {
        let baris = sqlx::query_as::<_, Pengguna>(
            "SELECT id, nama, email FROM pengguna ORDER BY id LIMIT 10",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(baris)
    }

    async fn tambah(&self, nama: &str, email: &str) -> Result<i64, RepoError> {
        let hasil = sqlx::query_as::<_, (i64,)>(
            "INSERT INTO pengguna (nama, email) VALUES ($1, $2) RETURNING id",
        )
        .bind(nama)
        .bind(email)
        .fetch_one(&self.pool)
        .await;

        match hasil {
            Ok((id,)) => Ok(id),
            // 23505 = unique_violation pada PostgreSQL.
            Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("23505") => {
                Err(RepoError::SudahAda)
            }
            Err(e) => Err(RepoError::Lain(e)),
        }
    }

    async fn hapus(&self, id: i64) -> Result<(), RepoError> {
        let hasil = sqlx::query("DELETE FROM pengguna WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        if hasil.rows_affected() == 0 {
            return Err(RepoError::TidakDitemukan);
        }
        Ok(())
    }
}

async fn coba_pool() -> Option<PgPool> {
    let url = std::env::var("DATABASE_URL").ok()?;
    match PgPoolOptions::new().max_connections(3).connect(&url).await {
        Ok(p) => Some(p),
        Err(e) => {
            eprintln!("gagal terhubung: {e}");
            None
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(pool) = coba_pool().await else {
        eprintln!(
            "DATABASE_URL belum diset / database tidak jalan.\n  \
             export DATABASE_URL=postgres://lab:lab@localhost:5432/lab"
        );
        return Ok(());
    };

    let repo = RepoPengguna::baru(pool.clone());

    let semua = repo.semua().await?;
    for p in semua.iter().take(3) {
        println!("  #{} {} <{}>", p.id, p.nama, p.email);
    }
    println!(
        "repo: {} pengguna, pertama = {:?}",
        semua.len(),
        semua.first().map(|p| p.nama.as_str())
    );

    let email = format!("repo-{}@example.com", std::process::id());
    let id = repo.tambah("Repo Tester", &email).await?;
    println!("tambah: id={id}");

    match repo.tambah("Duplikat", &email).await {
        Ok(_) => println!("duplikat: tidak terdeteksi (aneh)"),
        Err(e) => println!("duplikat: error {e:?}"),
    }

    repo.hapus(id).await?;
    match repo.hapus(id).await {
        Err(RepoError::TidakDitemukan) => println!("tidak ditemukan: None"),
        Err(e) => println!("error lain: {e}"),
        Ok(()) => println!("hapus kedua berhasil (aneh)"),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test yang butuh database: dilewati bila DATABASE_URL tidak diset.
    /// Pola ini membuat `cargo test` tetap hijau di mesin tanpa PostgreSQL.
    #[tokio::test]
    async fn repo_bisa_tambah_dan_hapus() {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            eprintln!("skip: DATABASE_URL tidak diset");
            return;
        };
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .expect("connect gagal");
        let repo = RepoPengguna::baru(pool);

        let email = format!("test-{}@example.com", std::process::id());
        let id = repo.tambah("Test", &email).await.expect("insert gagal");
        assert!(repo.hapus(id).await.is_ok());
        assert!(matches!(
            repo.hapus(id).await,
            Err(RepoError::TidakDitemukan)
        ));
    }
}
