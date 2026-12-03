# Demonstrasi Error Borrow Checker

File di direktori ini **sengaja tidak bisa dikompilasi**. Tujuannya: melatih
kamu membaca pesan compiler yang paling sering muncul di Rust.

File-file ini **tidak** terdaftar sebagai target Cargo (lihat `autoexamples =
false` di `Cargo.toml`), jadi `cargo check --all-targets` tetap bersih.

## Cara mencoba

```bash
rustc --edition 2024 02-ownership-and-borrowing/compile-fail/use_after_move.rs -o /tmp/out
```

Atau salin isinya ke `rust playground`/file sementara dan perhatikan pesan
error lengkapnya.

## Daftar

| File | Error | Ringkasan penyebab |
| --- | --- | --- |
| [`use_after_move.rs`](use_after_move.rs) | `E0382` | memakai nilai setelah kepemilikannya dipindahkan |
| [`two_mutable_borrows.rs`](two_mutable_borrows.rs) | `E0499` | dua referensi `&mut` pada saat bersamaan |
| [`dangling_reference.rs`](dangling_reference.rs) | `E0597` | referensi hidup lebih lama daripada data yang dipinjam |
| [`missing_lifetime.rs`](missing_lifetime.rs) | `E0106` | fungsi mengembalikan referensi tanpa lifetime yang jelas |

## Ringkasan perbaikan

### `E0382` — borrow of moved value

```text
let s = String::from("halo");
let t = s;
println!("{s}");     // error
```

Pilihan perbaikan:

1. Pakai `t` saja (nilai sudah pindah ke sana).
2. Pinjam: `let t = &s;` lalu `s` tetap valid.
3. Clone bila benar-benar butuh dua salinan: `let t = s.clone();`.

### `E0499` — cannot borrow as mutable more than once

```text
let a = &mut v;
let b = &mut v;   // error
```

Perbaikan: pakai satu referensi mutable, atau akhiri pemakaian yang pertama
lebih dulu (borrow kedua baru dibuat setelah `a` tidak dipakai lagi).

### `E0597` — does not live long enough

```text
let r;
{
    let s = String::from("x");
    r = &s;      // s dibebaskan di akhir blok
}
println!("{r}"); // error
```

Perbaikan: pindahkan `s` ke scope yang sama dengan `r`, atau simpan nilai owned
(`String`) alih-alih referensi.

### `E0106` — missing lifetime specifier

```text
fn terpanjang(x: &str, y: &str) -> &str   // error
```

Perbaikan: jelaskan hubungannya.

```text
fn terpanjang<'a>(x: &'a str, y: &'a str) -> &'a str
```

## Setelah membaca semua ini

Kembali ke lesson `ownership1`..`lifetimes2` dan pastikan kamu bisa menjelaskan
**penyebab** setiap error, bukan hanya perbaikannya. Borrow checker bukan
musuh — ia menangkap bug yang di bahasa lain baru terlihat di produksi.
