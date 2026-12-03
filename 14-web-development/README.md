# Fase 14 — Web Development dengan Axum

Fase ini menyatukan semuanya: async, error handling, serde, routing, middleware,
dan testing — menjadi REST API yang benar-benar berjalan.

> **Prasyarat:** fase 11 (async), fase 12 (HTTP), fase 13 (database, opsional
> untuk lesson berbasis SQL).

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/axum1.rs`](examples/axum1.rs) | `axum1` | routing, handler, `Path`, `Query`, `Json`, status code |
| 2 | [`examples/axum2.rs`](examples/axum2.rs) | `axum2` | CRUD lengkap, validasi, error response yang konsisten |
| 3 | [`examples/axum3.rs`](examples/axum3.rs) | `axum3` | state, middleware (tracing), konfigurasi, graceful shutdown |
| 4 | [`examples/axum4.rs`](examples/axum4.rs) | `axum4` | menguji handler tanpa membuka port (tower `oneshot`) |

```bash
cargo run --example axum1     # server di :3001
cargo run --example axum2     # server di :3002
cargo run --example axum3     # server di :3003
cargo test --example axum4    # test API tanpa port
```

Setiap server contoh berhenti sendiri setelah ~20 detik (dan menanggapi `Ctrl+C`)
supaya tidak menggantung saat dijalankan di skrip.

## Menguji dengan curl

```bash
curl -s localhost:3001/
curl -s localhost:3001/halo/budi
curl -s "localhost:3001/cari?q=rust"
curl -s -X POST localhost:3002/tugas \
  -H 'content-type: application/json' \
  -d '{"judul":"belajar axum"}'
```

## Prinsip REST API yang dipakai repo ini

1. **Gunakan method HTTP sesuai makna**: `GET` membaca, `POST` membuat,
   `PUT`/`PATCH` mengubah, `DELETE` menghapus.
2. **Path menyebut resource** (`/tugas`, `/tugas/{id}`), bukan aksi
   (`/buatTugas`).
3. **Status code bermakna**: 200, 201, 204, 400, 404, 409, 422, 500.
4. **Satu bentuk error** untuk semua endpoint:
   `{"error": {"kode": "validasi", "pesan": "..."}}`.
5. **Validasi di boundary** (saat request masuk), bukan berserakan di logika.
6. **Jangan bocorkan detail internal** ke client (SQL error, stack trace).
7. **Log request** (method, path, status, durasi) dengan `tracing`.

## Checklist progres

- [ ] `axum1` — bisa menambah route dan membaca `Path`/`Query`
- [ ] `axum2` — CRUD jalan: list, ambil, buat, ubah, hapus
- [ ] `axum2` — validasi mengembalikan 422 dengan pesan jelas
- [ ] `axum3` — log setiap request dan shutdown dengan `Ctrl+C`
- [ ] `axum4` — bisa menulis test API tanpa menjalankan server

Lanjut: [`../15-advanced-rust/README.md`](../15-advanced-rust/README.md)
