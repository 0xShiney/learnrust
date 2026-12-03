# Exercises

Latihan mandiri, dipisah dari lesson. Kerjakan **sendiri dulu**, baru bandingkan
dengan solusi.

## Cara pakai

```bash
# jalankan versi latihan (masih ada TODO)
cargo run --example ex_basics

# setelah selesai, bandingkan dengan solusi
cargo run --example sol_ex_basics
```

File latihan **sudah bisa dikompilasi** — ia mencetak placeholder dan komentar
`TODO` yang menandai bagian yang perlu kamu isi. Tujuannya: kamu tetap bisa
menjalankan, mengubah, dan melihat hasil sambil belajar.

## Daftar

| Tingkat | Latihan | Solusi | Topik |
| --- | --- | --- | --- |
| Beginner | `beginner/ex_basics.rs` | `beginner/solutions/ex_basics.rs` | variabel, fungsi, if, loop |
| Beginner | `beginner/ex_collections.rs` | `beginner/solutions/ex_collections.rs` | Vec, HashMap, iterator |
| Intermediate | `intermediate/ex_ownership.rs` | `intermediate/solutions/ex_ownership.rs` | ownership, borrow, slice |
| Intermediate | `intermediate/ex_data.rs` | `intermediate/solutions/ex_data.rs` | struct, enum, pattern matching |
| Intermediate | `intermediate/ex_errors.rs` | `intermediate/solutions/ex_errors.rs` | Result, error enum, `?` |
| Intermediate | `intermediate/ex_net.rs` | `intermediate/solutions/ex_net.rs` | TCP client, timeout, retry |
| Advanced | `advanced/ex_advanced.rs` | `advanced/solutions/ex_advanced.rs` | lifetime, error context, iterator |

Nama example untuk solusi diberi awalan `sol_`.

## Aturan main

1. Tulis solusi **tanpa** `unwrap()` pada input yang bisa salah.
2. Tambahkan test kecil di dalam file solusimu (`#[cfg(test)]`).
3. Setelah selesai, jalankan `cargo fmt` dan `cargo clippy --all-targets`.
4. Bandingkan solusimu dengan solusi resmi — jika berbeda tetapi sama-sama benar,
   itu bagus. Diskusikan trade-off-nya di catatanmu.
