//! # Lesson 13.01 — Query PostgreSQL dengan `sqlx`
//!
//! **Difficulty:** Lanjutan · **Fase:** 13-databases
//! **Konsep:** `PgConnection`, `query`, parameter `$1`, `fetch_*`, tipe hasil
//! **Prasyarat:** fase 11 (async), fase 12 (network dasar)
//! **Jalankan:** `DATABASE_URL=postgres://lab:lab@localhost:5432/lab cargo run --example postgres1`
//! **Prasyarat infra:** PostgreSQL berjalan + `sql/schema.sql` sudah dimuat
//! (lihat `13-databases/README.md`).
//! **Hasil belajar:** kamu bisa menjalankan query SQL dengan binding parameter
//! dan membaca hasilnya menjadi tipe Rust.
//!
//! ## Penjelasan
//!
//! `sqlx::query` menerima SQL dengan placeholder **posisional** `$1, $2` (gaya
//! PostgreSQL). Nilai dikirim terpisah dari teks SQL, sehingga tidak bisa
//! disalahgunakan untuk injection:
//!
//! ```text
//! sqlx::query("SELECT id, nama FROM pengguna WHERE email = $1")
//!     .bind(email)
//!     .fetch_optional(&pool).await?
//! ```
//!
//! Empat cara mengambil hasil:
//!
//! | Method | Hasil | Bila tidak ada baris |
//! | --- | --- | --- |
//! | `fetch_one` | satu baris | error `RowNotFound` |
//! | `fetch_optional` | `Option<row>` | `None` |
//! | `fetch_all` | `Vec<row>` | `Vec` kosong |
//! | `fetch` | stream baris | — |
//!
//! Ada dua gaya membaca kolom: `row.get::<T, _>("nama")` (dinamis) atau
//! `query_as::<_, (i64, String)>` (tuple/struct). Di contoh ini kita pakai
//! `query_as` karena lebih ringkas dan type-safe.
//!
//! Contoh **tidak** memakai `sqlx::query!` (makro compile-time), karena makro itu
//! membutuhkan `DATABASE_URL` saat **compile**. Repo ini ingin bisa
//! dikompilasi tanpa database. Di proyek nyata, makro tersebut sangat berguna.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! terhubung ke database
//! jumlah pengguna: 2
//! pengguna: (1, "Ana", "ana@example.com")
//! cari ana  : Some((1, "Ana"))
//! cari tidak ada: None
//! total baris: 2
//! ```
//!
//! Angka id bisa berbeda bila kamu sudah menambah data.
//!
//! ## Eksperimen
//!
//! 1. Ganti `fetch_optional` menjadi `fetch_one` pada pencarian yang tidak ada.
//!    Kamu mendapat error `RowNotFound` — bukti perbedaan keduanya.
//! 2. Tambahkan `ORDER BY nama DESC` pada query daftar dan lihat urutannya
//!    berubah.
//! 3. Coba `.bind(42)` pada query yang mengharapkan `TEXT` dan baca error tipe
//!    runtime dari PostgreSQL.
//!
//! ## Latihan
//!
//! Tulis `async fn hitung_tugas(pool: &PgPool, pengguna_id: i64) -> Result<i64, sqlx::Error>`
//! yang mengembalikan jumlah tugas milik pengguna (pakai `COUNT(*)` dan
//! `fetch_one`). Uji dengan id yang tidak ada — hasilnya harus `Ok(0)`, bukan error.
//!
//! ## Kesalahan umum
//!
//! Menyusun SQL dengan `format!("... WHERE email = '{}'", email)`. Selain rawan
//! injection, karakter kutip dalam input langsung merusak query. Selalu pakai
//! `.bind()`. Kesalahan kedua: lupa menjalankan skema sehingga muncul
//! `relation "pengguna" does not exist`.

use sqlx::postgres::PgPoolOptions;

/// Helper: membaca DATABASE_URL, atau keluar dengan pesan jelas.
fn database_url() -> Result<String, String> {
    std::env::var("DATABASE_URL").map_err(|_| {
        String::from(
            "DATABASE_URL belum diset. Contoh:\n  \
             export DATABASE_URL=postgres://lab:lab@localhost:5432/lab",
        )
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = match database_url() {
        Ok(url) => url,
        Err(pesan) => {
            eprintln!("{pesan}");
            return Ok(());
        }
    };

    // Pool dengan satu koneksi cukup untuk contoh ini.
    let pool = match PgPoolOptions::new().max_connections(2).connect(&url).await {
        Ok(pool) => pool,
        Err(e) => {
            eprintln!("gagal terhubung: {e}");
            eprintln!("pastikan `docker compose up -d` sudah dijalankan.");
            return Ok(());
        }
    };
    println!("terhubung ke database");

    // 1. Query tanpa parameter, ambil semua baris.
    let semua: Vec<(i64, String, String)> =
        sqlx::query_as("SELECT id, nama, email FROM pengguna ORDER BY id LIMIT 5")
            .fetch_all(&pool)
            .await?;
    println!("jumlah pengguna: {}", semua.len());
    if let Some(pertama) = semua.first() {
        println!("pengguna: {pertama:?}");
    }

    // 2. Query dengan parameter binding.
    let ana: Option<(i64, String)> =
        sqlx::query_as("SELECT id, nama FROM pengguna WHERE email = $1")
            .bind("ana@example.com")
            .fetch_optional(&pool)
            .await?;
    println!("cari ana  : {ana:?}");

    let tidak_ada: Option<(i64, String)> =
        sqlx::query_as("SELECT id, nama FROM pengguna WHERE email = $1")
            .bind("tidak-ada@example.com")
            .fetch_optional(&pool)
            .await?;
    println!("cari tidak ada: {tidak_ada:?}");

    // 3. Scalar query (satu kolom, satu baris).
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM pengguna")
        .fetch_one(&pool)
        .await?;
    println!("total baris: {}", total.0);

    Ok(())
}
