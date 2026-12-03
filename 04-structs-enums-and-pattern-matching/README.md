# Fase 04 — Struct, Enum, dan Pattern Matching

Fase ini mengubah kamu dari "menulis kode" menjadi "memodelkan data". Struct
dan enum adalah cara Rust menyatakan domain masalah; `match` adalah cara
membacanya.

> **Prasyarat:** fase 03 (koleksi & iterator).

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/structs1.rs`](examples/structs1.rs) | `structs1` | named field, tuple struct, unit struct, update syntax |
| 2 | [`examples/structs2.rs`](examples/structs2.rs) | `structs2` | `impl`, method, associated function, `&self` vs `self` |
| 3 | [`examples/enums1.rs`](examples/enums1.rs) | `enums1` | enum dengan data, `match`, method pada enum |
| 4 | [`examples/option1.rs`](examples/option1.rs) | `option1` | `Option<T>`, `map`, `and_then`, `unwrap_or` |
| 5 | [`examples/pattern1.rs`](examples/pattern1.rs) | `pattern1` | destructuring, `if let`, `let else`, nested pattern |
| 6 | [`examples/modeling1.rs`](examples/modeling1.rs) | `modeling1` | memodelkan state machine aplikasi |

```bash
cargo run --example structs1
cargo run --example modeling1
```

## Kapan struct, kapan enum?

- **Struct** — data yang **semua** field-nya ada pada saat yang sama
  (contoh: `User { name, email, umur }`).
- **Enum** — data yang berada di **salah satu** dari beberapa bentuk
  (contoh: `Status` bisa `Aktif`, `Ditangguhkan { alasan }`, atau `Dihapus`).

Kalau kamu tergoda menulis struct dengan banyak field `Option` yang saling
eksklusif, itu tanda kuat bahwa seharusnya enum. Compiler lalu memaksa
penanganan setiap kasus lewat `match` — tidak ada lagi field yang "mungkin
`None`".

## Checklist progres

- [ ] `structs1` — bisa membuat struct dengan `..default` dan tuple struct
- [ ] `structs2` — bisa membedakan method `&self` dan `self`
- [ ] `enums1` — bisa membuat enum yang membawa data berbeda per varian
- [ ] `option1` — bisa merangkai `map` + `and_then` tanpa `unwrap`
- [ ] `pattern1` — bisa memakai `let else` untuk early return
- [ ] `modeling1` — bisa merancang enum untuk state machine sederhana

## Latihan

- `exercises/intermediate/ex_data.rs` — `struct` dengan method, validasi, dan `retain`
- `exercises/intermediate/ex_data.rs` — enum berbentuk perintah (command)

Lanjut: [`../05-error-handling/README.md`](../05-error-handling/README.md)
