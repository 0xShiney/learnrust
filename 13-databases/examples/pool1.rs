//! # Lesson 13.02 — Connection pool dan transaksi
//!
//! **Difficulty:** Lanjutan · **Fase:** 13-databases
//! **Konsep:** `PgPool`, `begin`/`commit`/`rollback`, atomisitas, `RETURNING`
//! **Prasyarat:** `postgres1`
//! **Jalankan:** `DATABASE_URL=postgres://lab:lab@localhost:5432/lab cargo run --example pool1`
//! **Hasil belajar:** kamu bisa memakai pool bersama antar-handler dan menulis
//! transaksi yang tidak meninggalkan data setengah jadi.
//!
//! ## Penjelasan
//!
//! **Pool** mengelola sekumpulan koneksi yang dipakai ulang. Membuka koneksi
//! baru untuk setiap request lambat (handshake TCP + auth) dan bisa menghabiskan
//! `max_connections` server. Buat pool **sekali** di `main`, lalu bagikan sebagai
//! `PgPool` (yang `Clone` dan murah: hanya `Arc` di dalamnya).
//!
//! **Transaksi** mengelompokkan beberapa statement:
//!
//! ```text
//! let mut tx = pool.begin().await?;
//! sqlx::query("...").execute(&mut *tx).await?;
//! tx.commit().await?;      // atau drop(tx) -> rollback otomatis
//! ```
//!
//! Poin penting: jika `tx` di-drop tanpa `commit()`, semua perubahan
//! **dibatalkan** (rollback). Inilah jaring pengaman untuk error di tengah jalan,
//! termasuk saat `?` mengembalikan error lebih awal.
//!
//! `RETURNING id` membuat PostgreSQL mengembalikan nilai hasil insert, menghindari
//! query kedua.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! dibuat pengguna baru id=<id>
//! transaksi commit: 2 tugas tersimpan
//! transaksi rollback: 0 tugas tersimpan
//! selesai (data uji dibersihkan)
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `tx.commit()` dengan `drop(tx)` dan jalankan ulang: jumlah tugas
//!    menjadi 0 karena rollback.
//! 2. Hapus `ON CONFLICT DO NOTHING` pada insert pengguna dan jalankan dua kali —
//!    error unique violation muncul, dan transaksi otomatis rollback.
//! 3. Set `max_connections(1)` lalu jalankan dua query bersamaan dengan `join!`.
//!    Keduanya antre mengambil koneksi dari pool (bukan error).
//!
//! ## Latihan
//!
//! Buat `async fn transfer_tugas(pool: &PgPool, dari: i64, ke: i64, tugas: i64) -> Result<(), sqlx::Error>`
//! yang memindahkan satu tugas antar pengguna dalam satu transaksi. Batalkan
//! seluruh operasi bila salah satu pengguna tidak ada.
//!
//! ## Kesalahan umum
//!
//! Memakai `&pool` alih-alih `&mut *tx` saat mengeksekusi query di dalam
//! transaksi. Akibatnya query berjalan **di luar** transaksi sehingga rollback
//! tidak berpengaruh. Perhatikan tanda bintang deref: `&mut *tx`.

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

async fn siapkan_pool() -> Option<PgPool> {
    let url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!(
                "DATABASE_URL belum diset.\n  export DATABASE_URL=postgres://lab:lab@localhost:5432/lab"
            );
            return None;
        }
    };

    match PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(std::time::Duration::from_secs(3))
        .connect(&url)
        .await
    {
        Ok(pool) => Some(pool),
        Err(e) => {
            eprintln!("gagal terhubung: {e}");
            eprintln!("jalankan `docker compose up -d` di direktori 13-databases.");
            None
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(pool) = siapkan_pool().await else {
        return Ok(());
    };

    // --- Insert dengan RETURNING: satu round-trip, dapat id. ---
    let email = format!("pool-{}@example.com", std::process::id());
    let baris: (i64,) = sqlx::query_as(
        "INSERT INTO pengguna (nama, email) VALUES ($1, $2)
         ON CONFLICT (email) DO UPDATE SET nama = EXCLUDED.nama
         RETURNING id",
    )
    .bind("Pool Tester")
    .bind(&email)
    .fetch_one(&pool)
    .await?;
    let pengguna_id = baris.0;
    println!("dibuat pengguna baru id={pengguna_id}");

    // --- Transaksi yang berhasil di-commit ---
    let mut tx = pool.begin().await?;
    for judul in ["tugas A", "tugas B"] {
        sqlx::query("INSERT INTO tugas (pengguna_id, judul) VALUES ($1, $2)")
            // `&mut *tx`: eksekusi DI DALAM transaksi.
            .bind(pengguna_id)
            .bind(judul)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    let (jumlah,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tugas WHERE pengguna_id = $1")
        .bind(pengguna_id)
        .fetch_one(&pool)
        .await?;
    println!("transaksi commit: {jumlah} tugas tersimpan");

    // --- Transaksi yang dibatalkan (rollback) ---
    {
        let mut tx = pool.begin().await?;
        sqlx::query("INSERT INTO tugas (pengguna_id, judul) VALUES ($1, $2)")
            .bind(pengguna_id)
            .bind("tugas yang dibatalkan")
            .execute(&mut *tx)
            .await?;
        // tx di-drop tanpa commit -> rollback.
    }

    let (setelah,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tugas WHERE pengguna_id = $1")
        .bind(pengguna_id)
        .fetch_one(&pool)
        .await?;
    println!("transaksi rollback: {} tugas tersimpan", setelah - jumlah);

    // Bersihkan data uji (ON DELETE CASCADE menghapus tugasnya juga).
    sqlx::query("DELETE FROM pengguna WHERE id = $1")
        .bind(pengguna_id)
        .execute(&pool)
        .await?;
    println!("selesai (data uji dibersihkan)");

    Ok(())
}
