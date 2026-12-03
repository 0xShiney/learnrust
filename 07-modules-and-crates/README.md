# Fase 07 — Modul dan Organisasi Proyek

Sejauh ini hampir semua kode ada di satu file. Fase ini mengajarkan cara
memecahnya menjadi modul, mengatur visibilitas, dan memisahkan library dari
binary.

> **Prasyarat:** fase 06.

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/modules1.rs`](examples/modules1.rs) | `modules1` | `mod` inline, `pub`, path `crate::self::super` |
| 2 | [`examples/modules2/`](examples/modules2/main.rs) | `modules2` | modul di file terpisah, `mod.rs` vs `nama.rs` |
| 3 | [`examples/modules3/`](examples/modules3/main.rs) | `modules3` | library crate + binary, `use`, `pub use` (re-export) |

Buka juga library sungguhan di repo ini: [`../src/lib.rs`](../src/lib.rs) dengan
modul `text` dan `math`. Lesson `modules3` memakainya langsung.

```bash
cargo run --example modules1
cargo run --example modules2
cargo run --example modules3
cargo doc --no-deps --open   # lihat dokumentasi lib.rs dan modulnya
```

## Aturan visibilitas

| Penulisan | Terlihat dari |
| --- | --- |
| `fn f()` (tanpa `pub`) | modul itu dan anak-anaknya |
| `pub(crate) fn f()` | seluruh crate ini |
| `pub fn f()` | luar crate |
| `pub(super) fn f()` | modul induk |
| `pub(in crate::a)` | hanya dalam path `crate::a` |

Aturan default: **private**. Kamu membuka akses secara eksplisit, bukan
menutupnya. Ini kebalikan dari Java/Python dan menghasilkan API yang lebih kecil.

## Library vs binary

| Crate | File | Punya `main`? | Untuk |
| --- | --- | --- | --- |
| library | `src/lib.rs` | tidak | kode yang dipakai ulang, mudah dites |
| binary | `src/main.rs` | ya | program yang dijalankan |

Program yang tumbuh besar biasanya dipecah: logika ke `lib.rs` (bisa dites
tanpa menjalankan program), dan `main.rs` hanya membaca argumen lalu memanggil
library.

## Struktur file modul

```text
src/
├── lib.rs            # root library
├── text.rs           # modul `text` (file tunggal)
└── math/
    ├── mod.rs        # modul `math` dengan submodul
    └── geometry.rs   # submodul `math::geometry`
```

Rust 2018+ mengizinkan `math.rs` + direktori `math/` sebagai alternatif
`math/mod.rs`. **Jangan** memakai keduanya sekaligus — pilih satu gaya
(repo ini memakai `nama.rs`).

## Checklist progres

- [ ] `modules1` — bisa menulis `mod` inline dan mengatur `pub`
- [ ] `modules2` — bisa memecah modul ke beberapa file
- [ ] `modules3` — bisa memakai crate sendiri lewat `use rust_learning_lab::...`
- [ ] `cargo doc --no-deps --open` menampilkan dokumentasi modul `text` dan `math`
- [ ] Paham arti `crate::`, `self::`, dan `super::`

Lanjut: [`../08-testing-and-debugging/README.md`](../08-testing-and-debugging/README.md)
