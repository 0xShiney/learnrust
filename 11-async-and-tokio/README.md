# Fase 11 — Async Rust dan Tokio

Ini fase terbesar di repo. Async bukan "thread yang lebih cepat"; ia adalah model
eksekusi berbeda untuk pekerjaan yang **menunggu** (I/O), dijalankan oleh sebuah
**runtime**.

> **Prasyarat:** fase 05 (error handling), fase 09 (`Arc`, `Mutex`), fase 10
> (concurrency dasar). Kalau `threads1` belum jelas, ulangi dulu.

## 16 lesson berurutan

| # | File | Example | Yang dipelajari |
| --- | --- | --- | --- |
| 1 | [`examples/tokio1.rs`](examples/tokio1.rs) | `tokio1` | kenapa async ada; future itu lazy |
| 2 | [`examples/tokio2.rs`](examples/tokio2.rs) | `tokio2` | `async fn`, `.await`, eksekusi sekuensial |
| 3 | [`examples/tokio3.rs`](examples/tokio3.rs) | `tokio3` | future sebagai nilai; menyimpan & menjalankannya |
| 4 | [`examples/tokio4.rs`](examples/tokio4.rs) | `tokio4` | runtime: `#[tokio::main]`, current_thread vs multi_thread |
| 5 | [`examples/tokio5.rs`](examples/tokio5.rs) | `tokio5` | `tokio::spawn` dan `JoinHandle` |
| 6 | [`examples/tokio6.rs`](examples/tokio6.rs) | `tokio6` | `tokio::join!` — konkurensi bersamaan |
| 7 | [`examples/tokio7.rs`](examples/tokio7.rs) | `tokio7` | `tokio::select!` — siapa yang selesai lebih dulu |
| 8 | [`examples/tokio8.rs`](examples/tokio8.rs) | `tokio8` | timer: `sleep`, `interval`, `timeout` |
| 9 | [`examples/tokio9.rs`](examples/tokio9.rs) | `tokio9` | channel async: bounded vs unbounded, backpressure |
| 10 | [`examples/tokio10.rs`](examples/tokio10.rs) | `tokio10` | `tokio::sync::Mutex`, `RwLock`, shared state |
| 11 | [`examples/tokio11.rs`](examples/tokio11.rs) | `tokio11` | `spawn_blocking` dan kerja CPU-bound |
| 12 | [`examples/tokio12.rs`](examples/tokio12.rs) | `tokio12` | `tokio::fs` dan I/O file async |
| 13 | [`examples/tokio13.rs`](examples/tokio13.rs) | `tokio13` | TCP async: server echo + client |
| 14 | [`examples/tokio14.rs`](examples/tokio14.rs) | `tokio14` | HTTP async dengan `reqwest` |
| 15 | [`examples/tokio15.rs`](examples/tokio15.rs) | `tokio15` | stream async dan backpressure |
| 16 | [`examples/tokio16.rs`](examples/tokio16.rs) | `tokio16` | pembatalan, timeout, graceful shutdown |

```bash
cargo run --example tokio1
cargo run --example tokio2
cargo run --example tokio16
```

Contoh yang butuh jaringan (`tokio13`, `tokio14`) butuh koneksi internet atau
lokal; cara menjalankannya dijelaskan di header masing-masing file.

## Rangkuman mental model

1. `async fn` **tidak** menjalankan apa pun. Ia mengembalikan **future** — nilai
   yang berisi "cara" melakukan pekerjaan.
2. Future hanya bergerak kalau ada yang **poll** (`await`, `spawn`, `block_on`).
3. `.await` menyerahkan kendali ke runtime: task lain boleh jalan sementara
   future ini menunggu.
4. Runtime (Tokio) mengelola banyak task di sejumlah kecil thread. Ini membuat
   ribuan tugas I/O menjadi murah dibanding ribuan thread OS.
5. `async` **tidak** mempercepat kerja CPU. Untuk itu butuh `spawn_blocking`
   atau beberapa core.

## Kesalahan umum di fase ini

| Gejala | Penyebab | Solusi |
| --- | --- | --- |
| `future cannot be sent between threads safely` | `Rc`/`RefCell` di dalam task | pakai `Arc`/`Mutex` (async) |
| program "macet" | memakai `std::sync::Mutex` lalu `await` saat guard hidup | `tokio::sync::Mutex` |
| `cannot block on async` | `block_on` di dalam async | `await` biasa |
| hasil lebih lambat | kerja CPU di task async | `spawn_blocking` |
| deadlock saat channel penuh | bounded channel + producer & consumer satu task | pisahkan task |

## Checklist progres

- [ ] `tokio1` — bisa menjelaskan kenapa future tidak jalan tanpa `await`
- [ ] `tokio2` — bisa menunjukkan bedanya sekuensial vs `join!` lewat waktu
- [ ] `tokio3` — bisa menyimpan future di variabel lalu menjalankannya nanti
- [ ] `tokio4` — bisa memilih flavor runtime dan menjelaskan akibatnya
- [ ] `tokio5` — bisa spawn task dan menangani `JoinError`
- [ ] `tokio6` — bisa menjelaskan kenapa `join!` lebih cepat dari dua `await`
- [ ] `tokio7` — bisa memakai `select!` untuk timeout manual
- [ ] `tokio8` — bisa memakai `interval` dan `timeout`
- [ ] `tokio9` — bisa menjelaskan backpressure pada bounded channel
- [ ] `tokio10` — bisa memakai `tokio::sync::Mutex` dengan benar
- [ ] `tokio11` — bisa memindahkan kerja CPU ke `spawn_blocking`
- [ ] `tokio12` — bisa membaca/menulis file async
- [ ] `tokio13` — bisa menjalankan server TCP async dan client-nya
- [ ] `tokio14` — bisa memanggil HTTP API dengan `reqwest` async
- [ ] `tokio15` — bisa memakai `StreamExt` dan membatasi konkurensi
- [ ] `tokio16` — bisa membatalkan task secara aman dan graceful shutdown

Referensi utama: dokumentasi resmi Tokio di <https://tokio.rs/tokio/tutorial>
dan `tokio::sync` di <https://docs.rs/tokio/latest/tokio/sync/index.html>.

Lanjut: [`../12-networking/README.md`](../12-networking/README.md)
