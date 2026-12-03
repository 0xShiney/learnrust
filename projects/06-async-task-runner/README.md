# Proyek 6 — Async Task Runner

**Tingkat:** Lanjutan · **Fase terkait:** 11, 12, 10
**Bin:** `async-task-runner` · **File:** [`src/main.rs`](src/main.rs)
**Butuh internet:** tidak (tugas tiruan).

## Masalah

Menjalankan banyak tugas async dengan **batas konkurensi**, **timeout** per
percobaan, dan **retry** — pola yang dipakai worker produksi saat memanggil API
pihak ketiga.

## Kebutuhan

1. `--jumlah`, `--konkuren`, `--retry`, `--timeout-ms` dari `clap`.
2. Konkurensi dibatasi `JoinSet`: isi slot, dan setiap kali satu tugas selesai,
   ambil antrean berikutnya.
3. Timeout per percobaan dengan `tokio::time::timeout`.
4. Retry hanya untuk kegagalan sementara; setiap percobaan dilaporkan.
5. Ringkasan akhir: jumlah sukses/gagal, durasi, dan parameter yang dipakai.
6. Exit code 1 bila ada tugas gagal.
7. Test: tugas kelipatan 3 perlu 3 percobaan, retry berhasil, timeout terdeteksi
   (memakai `start_paused = true`).

## Contoh keluaran

```text
$ cargo run -q --release --bin async-task-runner -- --jumlah 6 --konkuren 2 --retry 3
tugas 1  sukses pada percobaan 1
tugas 2  sukses pada percobaan 1
tugas 3  sukses pada percobaan 3
tugas 4  sukses pada percobaan 1
tugas 5  gagal setelah 3 percobaan: timeout
tugas 6  sukses pada percobaan 1
5 sukses, 1 gagal, 617 ms (konkuren 2, retry 3)
```

## Langkah pengerjaan

1. Jalankan tanpa batas konkurensi (`join_all` manual) dan catat waktunya.
2. Tambahkan `JoinSet` dengan slot tetap; bandingkan lagi.
3. Tambahkan `timeout` dan periksa bahwa satu tugas lambat tidak menahan semua.
4. Tambahkan retry dengan jeda; lalu ganti jeda tetap menjadi exponential
   backoff + jitter dan jelaskan alasannya.
5. Tambahkan test dengan waktu virtual.

## Ekstensi

- Ganti tugas tiruan dengan `reqwest` ke endpoint nyata; tambahkan `--url`.
- Tambahkan `tracing` + `--verbose` untuk log per percobaan.
- Tambahkan metrik: p50/p95 durasi per tugas.
- Simpan hasil ke JSON dan muat ulang untuk melanjutkan tugas yang belum selesai.
