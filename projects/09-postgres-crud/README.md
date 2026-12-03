# Proyek 9 — PostgreSQL CRUD

**Tingkat:** Lanjutan · **Fase terkait:** 13, 05, 07
**Bin:** `postgres-crud` · **File:** [`src/main.rs`](src/main.rs)
**Butuh database:** ya (PostgreSQL 16).

## Masalah

Aplikasi CLI yang menyimpan tugas di PostgreSQL: tambah, daftar, tandai selesai,
hapus, dan statistik — tanpa `unwrap()` dan tanpa membocorkan error SQL mentah
ke pengguna.

## Menyiapkan database

```bash
docker compose -f 13-databases/docker-compose.yml up -d   # postgres://lab:lab@localhost:5432/lab
export DATABASE_URL=postgres://lab:lab@localhost:5432/lab
```

Skema dibuat otomatis (idempoten) saat aplikasi dijalankan pertama kali.

## Perintah

```bash
cargo run -q --bin postgres-crud -- list
cargo run -q --bin postgres-crud -- tambah --judul "belajar sqlx" --pengguna ani@contoh.id
cargo run -q --bin postgres-crud -- selesai --id 1
cargo run -q --bin postgres-crud -- hapus --id 1
cargo run -q --bin postgres-crud -- statistik
```

## Contoh keluaran

```text
$ cargo run -q --bin postgres-crud -- list
[ ]   1  belajar sqlx                   ani@contoh.id
[x]   2  baca dokumentasi               budi@contoh.id

$ cargo run -q --bin postgres-crud -- statistik
total tugas   : 2
selesai       : 1
belum selesai : 1
pengguna aktif: 2
```

Tanpa database, program mencetak instruksi menjalankan Docker dan keluar dengan
kode 1 (bukan panic).

## Kebutuhan teknis

1. `PgPoolOptions` dengan `acquire_timeout` 3 detik.
2. `query_as` runtime (bukan `query!`) agar kompilasi tidak butuh `DATABASE_URL`.
3. `INSERT ... ON CONFLICT DO UPDATE ... RETURNING id` untuk "cari atau buat"
   pengguna dalam satu perjalanan ke database.
4. Parameter terikat (`$1`), tidak pernah menyusun SQL dengan `format!`.
5. Hitung `rows_affected()` untuk membedakan "tidak ditemukan" dan sukses.
6. Statistik dengan `COUNT(*) FILTER (WHERE ...)`.

## Ekstensi

- Migrasi berversi dengan `sqlx::migrate!` dan folder `migrations/`.
- Transaksi: buat pengguna + tugas sebagai satu `sqlx::Transaction`.
- Subcommand `cari --teks` memakai `ILIKE` dan indeks trigram.
- Ganti `postgres` dengan `sqlite` dan bandingkan perbedaan tipe/SQL.
