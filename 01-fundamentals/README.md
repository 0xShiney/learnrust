# Fase 01 — Dasar-dasar Rust

Fondasi yang dipakai di seluruh fase berikutnya: variabel, tipe data, fungsi,
control flow, dan I/O sederhana.

> **Prasyarat:** fase 00 selesai (`cargo run --example hello1` berhasil).

## Daftar lesson (kerjakan berurutan)

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | `examples/hello1.rs` | `hello1` | `fn main`, `println!`, `format!` |
| 2 | [`examples/variables1.rs`](examples/variables1.rs) | `variables1` | `let`, immutability, tipe dasar |
| 3 | [`examples/variables2.rs`](examples/variables2.rs) | `variables2` | `mut`, `const`, `static`, shadowing |
| 4 | [`examples/types1.rs`](examples/types1.rs) | `types1` | scalar types, inference, `as` |
| 5 | [`examples/types2.rs`](examples/types2.rs) | `types2` | tuple dan array |
| 6 | [`examples/strings1.rs`](examples/strings1.rs) | `strings1` | `String` vs `&str` |
| 7 | [`examples/functions1.rs`](examples/functions1.rs) | `functions1` | fungsi, return value, expression vs statement |
| 8 | [`examples/control_flow1.rs`](examples/control_flow1.rs) | `control_flow1` | `if`, `match` dasar, `if let` |
| 9 | [`examples/loops1.rs`](examples/loops1.rs) | `loops1` | `loop`, `while`, `for`, label |
| 10 | [`examples/io1.rs`](examples/io1.rs) | `io1` | input stdin, `parse`, output |

```bash
cargo run --example hello1
cargo run --example variables1
# ...seterusnya
```

## Checklist progres

- [ ] `hello1` — bisa compile dan menjalankan program pertama
- [ ] `variables1` — paham kenapa variabel default-nya immutable
- [ ] `variables2` — bisa membedakan `mut`, `const`, dan shadowing
- [ ] `types1` — bisa menjelaskan kenapa `2 / 3` menghasilkan `0` untuk integer
- [ ] `types2` — bisa mengakses tuple dengan `.0` dan array dengan `[i]`
- [ ] `strings1` — bisa memilih antara `String` dan `&str`
- [ ] `functions1` — bisa menulis fungsi dengan return value tanpa `return`
- [ ] `control_flow1` — bisa memakai `match` dengan beberapa pattern
- [ ] `loops1` — bisa memakai `loop` yang mengembalikan nilai
- [ ] `io1` — bisa membaca input, parse, dan menangani input salah

## Latihan tambahan fase ini

- [`exercises/beginner/ex_basics.rs`](../exercises/beginner/ex_basics.rs) — konversi suhu
- [`exercises/beginner/ex_basics.rs`](../exercises/beginner/ex_basics.rs) — FizzBuzz dengan `match`

Solusi ada di `exercises/beginner/solutions/`. Kerjakan dulu, baru buka.

## Setelah fase ini

Kamu siap masuk ke topik paling khas Rust: **ownership**. Jangan lompat ke fase
lain sebelum fase 02 terasa masuk akal — hampir semua error Rust selanjutnya
berasal dari sini.

Lanjut: [`../02-ownership-and-borrowing/README.md`](../02-ownership-and-borrowing/README.md)
