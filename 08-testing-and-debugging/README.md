# Fase 08 — Testing dan Debugging

Kode yang tidak pernah dites adalah kode yang belum diketahui benar. Rust
menyediakan testing sebagai bagian dari `cargo`, bukan tambahan.

> **Prasyarat:** fase 07 (`src/lib.rs` dan modul).

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/tests1.rs`](examples/tests1.rs) | `tests1` | `#[test]`, `assert_eq!`, `#[cfg(test)]`, `mod tests` |
| 2 | [`examples/tests2.rs`](examples/tests2.rs) | `tests2` | `should_panic`, test error, helper, table-driven |
| 3 | [`examples/tests3.rs`](examples/tests3.rs) | `tests3` | `#[tokio::test]`, test async |
| 4 | [`examples/debug1.rs`](examples/debug1.rs) | `debug1` | `dbg!`, `tracing`, `RUST_LOG` |
| 5 | [`tests/integration_test.rs`](tests/integration_test.rs) | `cargo test --test integration_test` | integration test memakai library |

```bash
cargo test --examples        # jalankan test di dalam file lesson
cargo test --test integration_test
cargo test                   # unit + integration + doc test
cargo test -- --nocapture    # tampilkan println! dari dalam test
cargo run --example debug1
RUST_LOG=debug cargo run --example debug1
```

## Unit vs integration test

| | Unit test | Integration test |
| --- | --- | --- |
| Lokasi | di dalam file `src/` / example, `mod tests` | `tests/*.rs` |
| Akses | boleh menguji item **private** | hanya API publik |
| Tujuan | menguji satu fungsi/logika | menguji crate sebagai kotak hitam |
| Jalan dengan | `cargo test --lib` | `cargo test --test nama` |

Doc test (`///` berisi contoh kode) juga dieksekusi oleh `cargo test --doc`.
Itu cara terbaik memastikan contoh di dokumentasi tetap benar.

## Checklist progres

- [ ] `tests1` — bisa menulis unit test dan menjalankannya hanya untuk satu file
- [ ] `tests2` — bisa menguji kasus error dan panic
- [ ] `tests3` — bisa menulis test async dengan `#[tokio::test]`
- [ ] `debug1` — bisa memakai `dbg!` dan mengatur `RUST_LOG`
- [ ] `integration_test` — test terhadap API publik library berjalan hijau
- [ ] `cargo test --doc` hijau (doc test di `src/lib.rs`)

## Tips debugging yang efektif

1. **Reproduksi dulu**: buat test yang gagal sebelum memperbaiki bug.
2. **Persempit**: `dbg!` pada input dan output fungsi terakhir yang masih benar.
3. **Baca panic**: `RUST_BACKTRACE=1` menunjukkan frame terdekat dengan kode kamu.
4. **`assert!(cond, "{nilai:?}")`**: sertakan data di pesan assert supaya gagal
   tanpa perlu menjalankan ulang dengan print.
5. **Clippy**: `cargo clippy --all-targets` sering menemukan bug logika yang tidak
   ditangkap compiler.

Lanjut: [`../09-memory-and-smart-pointers/README.md`](../09-memory-and-smart-pointers/README.md)
