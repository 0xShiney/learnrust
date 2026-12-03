# Proyek 5 — Concurrent File Processor

**Tingkat:** Menengah–Lanjutan · **Fase terkait:** 09, 10, 08
**Bin:** `concurrent-file-processor` · **File:** [`src/main.rs`](src/main.rs)

## Masalah

Menghitung ukuran dan hash isi semua berkas dalam sebuah direktori, memakai
beberapa thread, lalu mendeteksi berkas dengan isi identik.

## Kebutuhan

1. Pipeline yang jelas: `Vec<PathBuf>` → channel pekerjaan → N worker →
   channel hasil → main.
2. Worker thread dibuat dengan `std::thread::scope` (tidak butuh `'static`).
3. `Receiver` dibagi dengan `Arc<Mutex<...>>`; kunci dilepas **sebelum** memproses
   berkas agar worker lain bisa mengambil pekerjaan.
4. Hash FNV-1a 64-bit (cukup untuk latihan; jangan untuk keamanan).
5. Tampilkan ringkasan: jumlah berkas, total byte, waktu, N berkas terbesar,
   dan jumlah berkas duplikat.
6. Error IO tidak boleh panic: berkas yang gagal dibaca dilewati.
7. Unit test: hash deterministik, berkas kecil, berkas hilang → `None`.

## Contoh keluaran

```text
$ cargo run -q --release --bin concurrent-file-processor -- 01-fundamentals --pekerja 4
10 berkas, 48213 byte, 4 worker, 3 ms
------------------------------------------------------------
    6218 byte  3f0a1c9d6b2e77aa  01-fundamentals/examples/loops1.rs
...
```

## Langkah pengerjaan

1. Tulis `kumpulkan_berkas()` dan cetak jumlahnya.
2. Tulis `proses_satu()` + `fnv1a()` beserta test.
3. Tambahkan channel pekerjaan dengan **satu** worker dulu.
4. Naikkan ke N worker; pastikan lock tidak dipegang saat `proses_satu`.
5. Tambahkan statistik dan deteksi duplikat.
6. Bandingkan waktu `--pekerja 1` vs `--pekerja 4` pada direktori besar.

## Ekstensi

- Ganti FNV dengan SHA-256 (`sha2`) dan jelaskan biayanya.
- Gunakan `rayon` dan bandingkan keterbacaan serta performanya.
- Tambahkan `--dry-run` dan `--hapus-duplikat` (hati-hati: destruktif).
- Batasi ukuran berkas yang dibaca (mis. lewati > 10 MB) dan jelaskan alasannya.
