# Fase 02 — Ownership, Borrowing, dan Lifetime

Ini fase terpenting di seluruh repo. Kalau ada satu hal yang membuat Rust
berbeda, itu adalah aturan ownership. Luangkan waktu; jangan buru-buru.

> **Prasyarat:** fase 01 (variabel, fungsi, tipe data).

## Tiga aturan ownership

Cukup tiga kalimat, dan semuanya ditegakkan compiler:

1. Setiap nilai punya **satu** pemilik (owner).
2. Hanya boleh ada satu pemilik pada satu waktu.
3. Saat pemilik keluar dari scope, nilainya **di-drop** (memori dibebaskan).

Semua error borrow checker berasal dari pelanggaran salah satu aturan itu.

## Daftar lesson (kerjakan berurutan)

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/ownership1.rs`](examples/ownership1.rs) | `ownership1` | stack vs heap, move |
| 2 | [`examples/ownership2.rs`](examples/ownership2.rs) | `ownership2` | `Copy` vs `Clone`, argumen fungsi |
| 3 | [`examples/ownership3.rs`](examples/ownership3.rs) | `ownership3` | mengembalikan nilai owned |
| 4 | [`examples/borrowing1.rs`](examples/borrowing1.rs) | `borrowing1` | referensi immutable `&T` |
| 5 | [`examples/borrowing2.rs`](examples/borrowing2.rs) | `borrowing2` | referensi mutable, aturan eksklusif |
| 6 | [`examples/borrowing3.rs`](examples/borrowing3.rs) | `borrowing3` | scope referensi & lifetime non-lexical |
| 7 | [`examples/slices1.rs`](examples/slices1.rs) | `slices1` | `&str` sebagai slice string |
| 8 | [`examples/slices2.rs`](examples/slices2.rs) | `slices2` | `&[T]` untuk array dan Vec |
| 9 | [`examples/lifetimes1.rs`](examples/lifetimes1.rs) | `lifetimes1` | anotasi lifetime di fungsi, elision |
| 10 | [`examples/lifetimes2.rs`](examples/lifetimes2.rs) | `lifetimes2` | lifetime di struct |

```bash
cargo run --example ownership1
cargo run --example borrowing2
```

## Contoh yang **sengaja gagal compile**

Direktori [`compile-fail/`](compile-fail/README.md) berisi program yang tidak
boleh berhasil dikompilasi. Itu latihan membaca pesan compiler, bukan bug repo:

| File | Error yang dilatih |
| --- | --- |
| `use_after_move.rs` | `E0382` use of moved value |
| `two_mutable_borrows.rs` | `E0499` dua borrow mutable |
| `dangling_reference.rs` | `E0597` borrowed value does not live long enough |
| `missing_lifetime.rs` | `E0106` missing lifetime specifier |

Cara menjalankannya secara manual:

```bash
rustc --edition 2024 02-ownership-and-borrowing/compile-fail/use_after_move.rs -o /tmp/x
```

Perhatikan bahwa file-file ini **tidak** didaftarkan sebagai target Cargo, jadi
`cargo check --all-targets` tetap hijau.

## Checklist progres

- [ ] `ownership1` — bisa menjelaskan kenapa `let s2 = s1;` membuat `s1` tidak valid
- [ ] `ownership2` — bisa membedakan tipe `Copy` dengan yang butuh `.clone()`
- [ ] `ownership3` — bisa memindahkan nilai keluar-masuk fungsi tanpa clone
- [ ] `borrowing1` — bisa memakai `&T` dan tahu kenapa lebih murah dari move
- [ ] `borrowing2` — bisa menjelaskan aturan "satu `&mut` atau banyak `&`"
- [ ] `borrowing3` — paham bahwa borrow berakhir di pemakaian terakhir (NLL)
- [ ] `slices1` — bisa menulis fungsi yang menerima `&str`
- [ ] `slices2` — bisa menulis fungsi yang menerima `&[T]`
- [ ] `lifetimes1` — bisa membaca `fn f<'a>(x: &'a str) -> &'a str`
- [ ] `lifetimes2` — bisa menaruh referensi di dalam struct
- [ ] Semua `compile-fail/*.rs` menghasilkan error yang kamu pahami

## Cara membaca error borrow checker

Compiler Rust memberi tiga bagian: **apa** yang salah, **kenapa** (dengan
menunjuk baris-baris terkait), dan **saran**. Selalu baca dari atas:

```text
error[E0382]: borrow of moved value: `s`
  --> src/main.rs:4:20
   |
 2 |     let s = String::from("halo");
   |         - move occurs because `s` has type `String` ...
 3 |     let t = s;
   |             - value moved here
 4 |     println!("{s}");
   |                ^ value borrowed here after move
```

Pola pemecahan masalah yang berguna:

1. Cari kata kunci (`moved`, `borrowed`, `does not live long enough`).
2. Lihat baris yang ditunjuk panah `^^^` (tempat error) dan `---` (asal nilai).
3. Pilih satu perbaikan: pinjam (`&`), clone bila data kecil dan memang perlu
   salinan, atau ubah desain agar fungsi mengembalikan nilai alih-alih menyimpan
   referensi.

Lanjut: [`../03-data-types-and-collections/README.md`](../03-data-types-and-collections/README.md)
