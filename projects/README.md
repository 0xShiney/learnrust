# Projects — 10 proyek bertingkat

Setiap proyek adalah **binary** yang berdiri sendiri. Kerjakan berurutan: proyek
1–3 tidak butuh jaringan/database, 4 butuh internet, 6–8 butuh async/Axum,
9 butuh PostgreSQL, dan 10 menggabungkan semuanya.

| # | Direktori | Bin | Tingkat | Topik utama | Butuh |
| --- | --- | --- | --- | --- | --- |
| 1 | `01-cli-calculator` | `cli-calculator` | Menengah | parser, clap, error, test | — |
| 2 | `02-file-search` | `file-search` | Menengah | filesystem, rekursi, IO | — |
| 3 | `03-word-counter` | `word-counter` | Pemula | HashMap, iterator, IO | — |
| 4 | `04-json-api-client` | `json-api-client` | Menengah | reqwest, serde, Option | internet |
| 5 | `05-concurrent-file-processor` | `concurrent-file-processor` | Menengah+ | thread, channel, hash | — |
| 6 | `06-async-task-runner` | `async-task-runner` | Lanjutan | tokio, JoinSet, retry | — |
| 7 | `07-tcp-chat-server` | `tcp-chat-server` | Lanjutan | TCP, broadcast, select! | — |
| 8 | `08-rest-api` | `rest-api` | Lanjutan | Axum, CRUD, test HTTP | — |
| 9 | `09-postgres-crud` | `postgres-crud` | Lanjutan | sqlx, SQL, pool | PostgreSQL |
| 10 | `10-final-project` | `taskhub` | Lanjutan | semuanya + persistensi | — |

```bash
cargo build --bins                       # semua proyek
cargo test --bin cli-calculator          # test satu proyek
cargo run --bin word-counter -- README.md
```

## Spesifikasi singkat

### 1. CLI Calculator
Parser ekspresi dengan prioritas operator dan kurung. Input salah → pesan jelas,
exit 1, tanpa panic. Wajib punya unit test parser.

### 2. File Search
Cari substring di seluruh berkas sebuah direktori; lewati `target`/`.git`;
opsi `-i` dan `--maks`; laporkan jumlah hasil; exit 1 bila kosong.

### 3. Word Counter
Frekuensi kata dari berkas atau stdin; N teratas; opsi stopword; urutan
deterministik (jumlah menurun, lalu abjad).

### 4. JSON API Client
Ambil JSON dari URL (default GitHub API), periksa status sebelum parsing, struct
respons serba `Option`, timeout, `--mentah` untuk debugging.

### 5. Concurrent File Processor
Worker thread + channel; hitung ukuran dan hash FNV-1a setiap berkas; N terbesar;
deteksi duplikat; bandingkan waktu 1 vs 4 worker.

### 6. Async Task Runner
`JoinSet` dengan batas konkurensi, timeout per percobaan, retry dengan jeda,
ringkasan hasil, dan test waktu virtual (`start_paused`).

### 7. TCP Chat Server
Broadcast pesan antar klien; tangani `Lagged`; mode `--demo` menjalankan dua
klien otomatis supaya bisa diverifikasi tanpa terminal interaktif.

### 8. REST API
CRUD `tugas` dengan Axum, validasi 422, error JSON konsisten, `TraceLayer`,
graceful shutdown, dan test `oneshot` tanpa port.

### 9. PostgreSQL CRUD
Subcommand `list/tambah/selesai/hapus/statistik`; skema idempoten; parameter
terikat; laporan ramah saat `DATABASE_URL` tidak ada.

### 10. TaskHub (akhir)
REST API dengan tag, filter, pencarian, statistik, dan persistensi JSON antar
restart. Ganti penyimpanan JSON dengan PostgreSQL untuk versi produksi.

## Rubrik penilaian mandiri

Untuk setiap proyek, nilai dirimu pada:

1. **Kompilasi bersih** — `cargo clippy --bin <nama> -- -D warnings` lolos.
2. **Error handling** — tidak ada `unwrap()` pada input/jaringan/IO.
3. **Test** — minimal satu test untuk logika inti dan satu untuk kasus gagal.
4. **Antarmuka** — pesan bantuan `--help` jelas; exit code benar.
5. **Keterbacaan** — nama jelas, fungsi pendek, komentar menjelaskan *mengapa*.
