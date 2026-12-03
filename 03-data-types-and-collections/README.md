# Fase 03 — Struktur Data dan Koleksi

Sekarang kamu sudah paham ownership. Fase ini mengisi "kotak alat" harian:
`Vec`, `HashMap`, `HashSet`, dan iterator — empat benda yang akan kamu pakai
hampir di setiap program Rust.

> **Prasyarat:** fase 02 (ownership & borrowing). Signature seperti
> `fn f(data: &[i32])` akan terus muncul di sini.

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/vec1.rs`](examples/vec1.rs) | `vec1` | `Vec<T>`, push/pop, `get`, `retain`, `drain` |
| 2 | [`examples/hashmap1.rs`](examples/hashmap1.rs) | `hashmap1` | `HashMap`, `entry`, iterasi |
| 3 | [`examples/hashset1.rs`](examples/hashset1.rs) | `hashset1` | `HashSet`, union/intersection |
| 4 | [`examples/iterators1.rs`](examples/iterators1.rs) | `iterators1` | `iter`, `iter_mut`, `into_iter`, `map`, `filter`, `collect` |
| 5 | [`examples/iterators2.rs`](examples/iterators2.rs) | `iterators2` | `fold`, `sum`, `zip`, `enumerate`, lazy evaluation |
| 6 | [`examples/sorting1.rs`](examples/sorting1.rs) | `sorting1` | `sort`, `sort_by_key`, `binary_search` |
| 7 | [`examples/wordcount1.rs`](examples/wordcount1.rs) | `wordcount1` | studi kasus gabungan semua koleksi |

```bash
cargo run --example vec1
cargo run --example iterators1
```

## Ringkasan pemilihan koleksi

| Kebutuhan | Tipe |
| --- | --- |
| deretan elemen yang bisa tumbuh | `Vec<T>` |
| cari berdasarkan key | `HashMap<K, V>` |
| cek keanggotaan / dedup | `HashSet<T>` |
| key terurut, ambil rentang | `BTreeMap<K, V>` |
| antrean FIFO | `VecDeque<T>` |
| teks | `String` / `&str` |
| ukuran tetap, stack | `[T; N]` |

## Checklist progres

- [ ] `vec1` — bisa memilih antara `v[i]` dan `v.get(i)`
- [ ] `hashmap1` — bisa memakai `entry().or_insert()`
- [ ] `hashset1` — bisa menghitung irisan dua himpunan
- [ ] `iterators1` — paham beda `iter`, `iter_mut`, `into_iter`
- [ ] `iterators2` — bisa memakai `fold` menggantikan loop manual
- [ ] `sorting1` — bisa mengurutkan struct dengan `sort_by_key`
- [ ] `wordcount1` — berhasil mengerjakan studi kasus tanpa melihat solusi

## Latihan

- `exercises/beginner/ex_collections.rs` — statistik daftar angka
- `exercises/intermediate/ex_data.rs` — keranjang belanja: `struct` + `Vec` + agregasi

Lanjut: [`../04-structs-enums-and-pattern-matching/README.md`](../04-structs-enums-and-pattern-matching/README.md)
