# Fase 13 — Database

Hampir semua aplikasi butuh menyimpan data. Fase ini memakai PostgreSQL +
`sqlx`, keduanya gratis dan bisa dijalankan lokal.

> **Prasyarat:** fase 11 (async), fase 05 (error handling).

## Kenapa PostgreSQL dan `sqlx`?

- **PostgreSQL** — database relasional open source dengan tipe data kaya, JSON,
  index kuat, dan dukungan transaksi penuh. Gratis, tanpa layanan berbayar.
- **`sqlx`** — driver async murni Rust (tanpa `libpq`), mendukung pooling,
  transaksi, dan compile-time query checking opsional. Cocok untuk Tokio.

Alternatif: `diesel` (ORM sinkron), `sea-orm` (ORM async). Keduanya bagus, tapi
`sqlx` membuat SQL eksplisit — lebih baik untuk belajar.

## Menyiapkan database lokal (Docker)

```bash
cd 13-databases
docker compose up -d          # menjalankan postgres di port 5432
docker compose logs -f db     # lihat status siap
```

Berkas terkait:

| File | Isi |
| --- | --- |
| [`docker-compose.yml`](docker-compose.yml) | service PostgreSQL 16 + healthcheck |
| [`sql/schema.sql`](sql/schema.sql) | tabel contoh + seed data |

Muat skema (sekali saja):

```bash
docker compose exec -T db psql -U lab -d lab < sql/schema.sql
```

Tanpa Docker? Pasang PostgreSQL lokal lalu buat database `lab` dengan user `lab`.

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/postgres1.rs`](examples/postgres1.rs) | `postgres1` | connect, `query`, `fetch_one`, parameter binding |
| 2 | [`examples/pool1.rs`](examples/pool1.rs) | `pool1` | connection pool, transaksi, rollback |
| 3 | [`examples/repository1.rs`](examples/repository1.rs) | `repository1` | repository pattern, error mapping, migrasi |

```bash
export DATABASE_URL=postgres://lab:lab@localhost:5432/lab
cargo run --example postgres1
cargo run --example pool1
cargo run --example repository1
```

Semua contoh **mengompilasi tanpa database**; mereka hanya gagal saat dijalankan
bila `DATABASE_URL` tidak diset. Contoh akan mencetak petunjuk dan keluar dengan
kode error alih-alih panic.

## Aturan keamanan yang tidak boleh dilanggar

1. **Selalu pakai parameter binding** (`$1`, `$2`), jangan menyusun SQL dengan
   `format!`. Itu satu-satunya cara mencegah SQL injection.
2. **Jangan pernah commit kredensial.** Simpan di environment variable atau file
   `.env` yang di-ignore.
3. **Batasi user database** sesuai kebutuhan aplikasi (bukan superuser).
4. **Selalu tangani error** — koneksi bisa gagal kapan saja.
5. **Gunakan transaksi** untuk operasi yang harus atomik.

## Checklist progres

- [ ] `docker compose up -d` berjalan dan `psql` bisa connect
- [ ] `sql/schema.sql` termuat tanpa error
- [ ] `postgres1` — bisa query dengan parameter `$1`
- [ ] `pool1` — bisa memakai pool dan transaksi (commit & rollback)
- [ ] `repository1` — bisa menjelaskan kenapa repository memisahkan SQL dari handler

Lanjut: [`../14-web-development/README.md`](../14-web-development/README.md)
