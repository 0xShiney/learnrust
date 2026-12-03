# Fase 15 — Advanced Rust

Topik yang membuat Rust terasa "dalam": macro, pinning, unsafe yang terkendali,
FFI, layout memori, dan praktik produksi.

> **Prasyarat:** fase 02 (ownership), fase 06 (trait), fase 09 (smart pointer),
> fase 11 (async). **Jangan** lompat ke `unsafe1` sebelum fase-fase itu nyaman.

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/macros1.rs`](examples/macros1.rs) | `macros1` | `macro_rules!`, fragment specifier, hygiene |
| 2 | [`examples/macros2.rs`](examples/macros2.rs) | `macros2` | repetisi `$($x),*`, nested macro, kapan **tidak** memakai macro |
| 3 | [`examples/build1.rs`](examples/build1.rs) | `build1` | build script: `cargo:rustc-env`, `rerun-if-changed` |
| 4 | [`examples/pin1.rs`](examples/pin1.rs) | `pin1` | `Pin<P>`, `Unpin`, kenapa async butuh `Pin` |
| 5 | [`examples/unsafe1.rs`](examples/unsafe1.rs) | `unsafe1` | raw pointer, invariant, `unsafe fn`, kapan boleh |
| 6 | [`examples/ffi_layout1.rs`](examples/ffi_layout1.rs) | `ffi_layout1` | `extern "C"`, `repr(C)`, `size_of`/`align_of` |
| 7 | [`examples/perf1.rs`](examples/perf1.rs) | `perf1` | pengukuran, `black_box`, alokasi, benchmark sederhana |

```bash
cargo run --example macros1
cargo run --example pin1
cargo run --example unsafe1
cargo run --release --example perf1   # butuh optimasi agar angkanya bermakna
```

## Stable vs nightly

| Fitur | Status |
| --- | --- |
| `macro_rules!` | stable |
| procedural macro (derive) | stable (dibuat di crate terpisah) |
| `Pin`, `Unpin` | stable |
| `unsafe`, raw pointer, `extern "C"` | stable |
| `repr(C)`, `repr(transparent)`, `repr(u8)` | stable |
| `no_std` | stable (butuh setup khusus, di luar repo ini) |
| `#![feature(...)]`, intrinsic tertentu | **nightly** |
| `simd` portabel (`std::simd`) | nightly |
| `async fn` di trait | stable (RPITIT), sebagian pola masih berubah |

Repo ini **hanya memakai stable**. Jika kamu menemukan dokumentasi yang meminta
`#![feature(...)]`, itu nightly — aktifkan hanya untuk eksperimen:

```bash
rustup toolchain install nightly
cargo +nightly run --example nama
```

## Prinsip unsafe

1. `unsafe` **tidak** mematikan borrow checker atau type checker. Ia hanya
   membuka lima kemampuan tambahan (deref raw pointer, akses field union, panggil
   `unsafe fn`, akses `static mut`, implementasi trait `unsafe`).
2. Setiap blok `unsafe` **wajib** punya komentar `// SAFETY:` yang menjelaskan
   mengapa invariant terpenuhi.
3. Sebelum menulis `unsafe`, tanyakan: apakah `std` sudah punya solusinya
   (`Cell`, `RefCell`, `Mutex`, `Atomic`, `MaybeUninit`)?
4. Kode `unsafe` harus diisolasi di modul kecil dengan API yang aman.

## Checklist progres

- [ ] `macros1` — bisa menulis macro dengan satu dan beberapa argumen
- [ ] `macros2` — bisa memakai repetisi untuk N argumen
- [ ] `build1` — paham kapan build script dijalankan ulang
- [ ] `pin1` — bisa menjelaskan kenapa `Box::pin` dipakai untuk future
- [ ] `unsafe1` — bisa menulis `unsafe` dengan komentar `// SAFETY:`
- [ ] `ffi_layout1` — bisa menjelaskan kenapa `repr(C)` penting untuk FFI
- [ ] `perf1` — bisa mengukur sebelum dan sesudah optimasi

Lanjut: kerjakan `projects/` lalu ulangi fase yang masih terasa kabur.
