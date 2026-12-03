# Fase 06 — Trait, Generics, dan Lifetime

Tiga mekanisme abstraksi Rust: **generic** (kode untuk banyak tipe),
**trait** (kontrak perilaku), dan **lifetime** (hubungan umur referensi).

> **Prasyarat:** fase 02 (lifetime dasar), fase 05 (error handling).

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/generics1.rs`](examples/generics1.rs) | `generics1` | generic function/struct, monomorphization |
| 2 | [`examples/traits1.rs`](examples/traits1.rs) | `traits1` | mendefinisikan & mengimplementasikan trait |
| 3 | [`examples/traits2.rs`](examples/traits2.rs) | `traits2` | default method, bounds, `where`, `impl Trait` |
| 4 | [`examples/derive1.rs`](examples/derive1.rs) | `derive1` | `Display` vs `Debug`, `PartialOrd`, `Default`, `From` |
| 5 | [`examples/trait_objects1.rs`](examples/trait_objects1.rs) | `trait_objects1` | `dyn Trait`, dispatch statis vs dinamis |
| 6 | [`examples/associated_types1.rs`](examples/associated_types1.rs) | `associated_types1` | associated type, generic trait, `Iterator` |
| 7 | [`examples/api_design1.rs`](examples/api_design1.rs) | `api_design1` | desain API: `AsRef`, `Into`, `impl Trait` |

```bash
cargo run --example generics1
cargo run --example trait_objects1
```

## Statis vs dinamis dalam satu paragraf

Generic memakai dispatch **statis**: compiler membuat versi fungsi untuk setiap
tipe konkret (*monomorphization*), sehingga cepat tapi menambah ukuran binary.
`dyn Trait` memakai dispatch **dinamis** (vtable): satu versi kode, cocok untuk
koleksi campuran, dengan sedikit biaya indirection. Pakai generic sebagai default,
dan `dyn` ketika kamu butuh menyimpan banyak tipe berbeda dalam satu koleksi.

## Checklist progres

- [ ] `generics1` — bisa menulis fungsi generic dengan trait bound
- [ ] `traits1` — bisa membuat trait dan mengimplementasikannya untuk dua tipe
- [ ] `traits2` — bisa memakai default method dan `where` clause
- [ ] `derive1` — tahu beda `Display` (harus manual) dan `Debug` (bisa derive)
- [ ] `trait_objects1` — bisa menjelaskan kapan `Vec<Box<dyn Trait>>` diperlukan
- [ ] `associated_types1` — paham kenapa `Iterator` memakai associated type
- [ ] `api_design1` — bisa memilih parameter `&str` vs `impl AsRef<str>`

Lanjut: [`../07-modules-and-crates/README.md`](../07-modules-and-crates/README.md)
