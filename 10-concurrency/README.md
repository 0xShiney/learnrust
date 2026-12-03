# Fase 10 — Concurrency

Rust tidak membuat program paralel menjadi mudah secara otomatis, tapi ia
membuatnya **aman**: data race menjadi error kompilasi, bukan bug produksi yang
muncul sekali sebulan.

> **Prasyarat:** fase 09 (`Arc`, `Mutex`, `Send`/`Sync`).

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/threads1.rs`](examples/threads1.rs) | `threads1` | `thread::spawn`, `join`, `move` closure |
| 2 | [`examples/channels1.rs`](examples/channels1.rs) | `channels1` | `mpsc`, message passing, `recv`/`try_recv` |
| 3 | [`examples/shared_state1.rs`](examples/shared_state1.rs) | `shared_state1` | `Arc<Mutex>`, `RwLock`, scope guard |
| 4 | [`examples/atomics1.rs`](examples/atomics1.rs) | `atomics1` | `AtomicUsize`, `Ordering`, CAS |
| 5 | [`examples/parallel1.rs`](examples/parallel1.rs) | `parallel1` | memproses banyak file/pekerjaan paralel |
| 6 | [`examples/deadlock1.rs`](examples/deadlock1.rs) | `deadlock1` | deadlock, `try_lock`, urutan lock |

```bash
cargo run --example threads1
cargo run --example parallel1
```

## Concurrency ≠ parallelism

- **Concurrency**: banyak tugas berjalan "bersamaan" secara logis (bisa
  bergantian pada satu core). Tujuan: tidak memblokir saat menunggu I/O.
- **Parallelism**: banyak tugas benar-benar berjalan **pada saat yang sama** di
  beberapa core. Tujuan: mempercepat kerja CPU-bound.

Menambah thread tidak mempercepat I/O yang menunggu (itu tugas async, fase 11),
dan menambah thread pada kerja CPU-bound hanya membantu sampai jumlah core
terpakai.

## `Send` dan `Sync`

| Trait | Arti | Contoh |
| --- | --- | --- |
| `Send` | aman dipindahkan ke thread lain | `String`, `Vec<T>`, `Arc<T>` |
| `Sync` | aman dipinjam dari beberapa thread | `i32`, `Mutex<T>`, `AtomicUsize` |
| bukan `Send` | `Rc<T>`, `RefCell<T>` | pakai `Arc`/`Mutex` |

Compiler memeriksa ini otomatis. Error `E0277: cannot be sent between threads
safely` berarti kamu membawa tipe yang salah ke dalam thread.

## Checklist progres

- [ ] `threads1` — bisa spawn + join dan mengambil nilai kembali
- [ ] `channels1` — bisa memakai `mpsc` untuk mengirim pesan antar-thread
- [ ] `shared_state1` — bisa membagi counter dengan `Arc<Mutex>` tanpa race
- [ ] `atomics1` — paham kenapa `fetch_add` lebih murah dari `Mutex` untuk counter
- [ ] `parallel1` — bisa memproses banyak tugas paralel dengan hasil terurut
- [ ] `deadlock1` — bisa menjelaskan penyebab deadlock dan cara menghindarinya

Lanjut: [`../11-async-and-tokio/README.md`](../11-async-and-tokio/README.md)
