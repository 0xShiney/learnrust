# Fase 05 — Error Handling

Rust memisahkan dua jenis kegagalan: yang **tidak bisa dipulihkan** (`panic!`)
dan yang **bisa dipulihkan** (`Result<T, E>`). Fase ini mengajarkan kapan
memakai masing-masing dan bagaimana membangun error yang informatif.

> **Prasyarat:** fase 04 (`Result` dan `Option` sudah muncul di sana).

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/result1.rs`](examples/result1.rs) | `result1` | `Result`, `match`, `unwrap_or`, `map_err` |
| 2 | [`examples/question1.rs`](examples/question1.rs) | `question1` | operator `?`, konversi error dengan `From` |
| 3 | [`examples/custom_error1.rs`](examples/custom_error1.rs) | `custom_error1` | enum error, `Display`, `std::error::Error` |
| 4 | [`examples/anyhow_thiserror1.rs`](examples/anyhow_thiserror1.rs) | `anyhow_thiserror1` | `anyhow` untuk aplikasi, `thiserror` untuk library |
| 5 | [`examples/panic1.rs`](examples/panic1.rs) | `panic1` | `panic!`, `expect`, `catch_unwind`, backtrace |

```bash
cargo run --example result1
cargo run --example custom_error1
RUST_BACKTRACE=1 cargo run --example panic1
```

## Aturan praktis

| Situasi | Pilihan |
| --- | --- |
| bug programmer (indeks salah, invariant rusak) | `panic!` / `assert!` |
| input pengguna tidak valid | `Result` dengan error yang bisa ditampilkan |
| nilai mungkin tidak ada, bukan error | `Option` |
| fungsi library, pemanggil perlu membedakan jenis error | enum error + `thiserror` |
| aplikasi/binari, error hanya perlu dilaporkan | `anyhow::Result` |

**Jangan** memakai `unwrap()` di kode yang bisa menerima input luar. Ia
mengubah error yang bisa ditangani menjadi crash.

## Checklist progres

- [ ] `result1` — bisa memakai `?`-style branching dengan `match`
- [ ] `question1` — paham bahwa `?` memanggil `From::from` pada error
- [ ] `custom_error1` — berhasil membuat error enum + `Display` + `Error`
- [ ] `anyhow_thiserror1` — bisa memilih crate yang tepat beserta alasannya
- [ ] `panic1` — bisa membaca backtrace dan tahu kapan panic tepat

## Latihan

- `exercises/intermediate/ex_errors.rs` — validator input dengan error enum
- `exercises/advanced/ex_advanced.rs` — pipeline dengan konteks error

Lanjut: [`../06-traits-generics-and-lifetimes/README.md`](../06-traits-generics-and-lifetimes/README.md)
