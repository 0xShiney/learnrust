# Proyek 8 — REST API (Axum)

**Tingkat:** Lanjutan · **Fase terkait:** 14, 05, 08
**Bin:** `rest-api` · **File:** [`src/main.rs`](src/main.rs)
**Butuh database:** tidak (in-memory; versi SQL ada di proyek 9).

## Masalah

REST API `tugas` dengan CRUD lengkap, validasi, error konsisten, log request,
dan test yang tidak membuka port.

## Endpoint

| Method | Path | Sukses | Gagal |
| --- | --- | --- | --- |
| GET | `/health` | 200 `ok` | — |
| GET | `/tugas?selesai=true` | 200 daftar | — |
| GET | `/tugas/{id}` | 200 | 404 |
| POST | `/tugas` | 201 + item | 422 |
| PUT | `/tugas/{id}` | 200 | 404 / 422 |
| DELETE | `/tugas/{id}` | 204 | 404 |

Error selalu berbentuk `{"error":{"kode":"...","pesan":"..."}}`.

## Kebutuhan

1. Satu `ApiError` dengan `IntoResponse` (validasi 422, tidak ditemukan 404,
   internal 500 tanpa membocorkan detail).
2. Validasi judul: tidak kosong, maksimal 100 karakter.
3. `TraceLayer` untuk log, `tracing_subscriber` dengan `RUST_LOG`.
4. Graceful shutdown (`Ctrl+C` atau `--detik`).
5. Router dipisah dari `main` supaya bisa diuji dengan `oneshot`.
6. Test: alur CRUD lengkap dan validasi judul kosong.

## Contoh

```text
$ cargo run -q --bin rest-api -- --port 8080 --detik 5 &
$ curl -s -X POST localhost:8080/tugas -H 'content-type: application/json' -d '{"judul":"belajar"}'
{"id":1,"judul":"belajar","selesai":false}
$ curl -s "localhost:8080/tugas?selesai=false"
[{"id":1,"judul":"belajar","selesai":false}]
```

## Langkah pengerjaan

1. Buat `/health`, lalu `/tugas` GET dan POST dengan `State`.
2. Tambahkan GET/PUT/DELETE per-id dan `ApiError`.
3. Tambahkan validasi + test.
4. Tambahkan `TraceLayer` dan periksa log di terminal.
5. Ganti `HashMap` dengan `PgPool` + repository dari `13-databases`.

## Ekstensi

- Paginasi (`?limit=&offset=`) dan pengurutan.
- Autentikasi bearer token sederhana (bandingkan dengan sesi sungguhan).
- Migrasi skema dengan `sqlx::migrate!` dan jalankan saat startup.
- Dokumentasi OpenAPI (`utoipa`) — jelaskan biaya memeliharanya.
