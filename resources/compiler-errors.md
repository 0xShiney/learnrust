# Compiler Errors — cara membaca dan memperbaiki

Pesan error Rust panjang karena ia mencoba mengajari, bukan hanya menolak.
Bacalah **dari atas**: kode error, ringkasan satu baris, lalu lokasi, lalu saran.

## Cara membaca error

```text
error[E0382]: borrow of moved value: `s`        <- 1. apa yang salah
  --> src/main.rs:4:20                          <- 2. di mana
   |
 3 | let t = s;                                 <- 3. konteks
   |         - value moved here
 4 | println!("{s}");                           <- 4. titik masalah
   |            ^ value borrowed here after move
   = note: ...                                  <- 5. penjelasan tambahan
help: consider cloning the value ...            <- 6. saran konkret
```

Kode error tidak berubah antar versi — cari `E0382` di dokumentasi atau mesin
pencari untuk penjelasan panjang.

## Error yang paling sering muncul

| Kode | Pesan | Penyebab umum | Perbaikan |
| --- | --- | --- | --- |
| E0382 | borrow of moved value | memakai nilai setelah dipindah | `clone()`, atau pinjam `&` |
| E0502 | cannot borrow as mutable ... as immutable | pinjaman bercampur | akhiri pinjaman immutable lebih dulu |
| E0499 | two mutable borrows | dua `&mut` sekaligus | pisahkan scope atau pakai indeks |
| E0596 | cannot borrow as mutable | binding tidak `mut` | tambahkan `mut` |
| E0308 | mismatched types | tipe salah | lihat "expected ... found ..." |
| E0277 | trait bound not satisfied | generic butuh trait | tambahkan bound atau `derive` |
| E0106 | missing lifetime specifier | output ambigu | tambahkan `<'a>` |
| E0433 | failed to resolve | path/import salah | perbaiki `use` atau nama crate |
| E0658 | unstable feature | butuh nightly | hindari, atau `cargo +nightly` |
| E0425 | cannot find value | typo/nama salah | perbaiki nama atau import |

## Contoh nyata

### borrow of moved value

```rust
let s = String::from("halo");
let t = s;
println!("{s}"); // error[E0382]
```

Perbaikan: `let t = s.clone();` atau ubah menjadi `let t = &s;`.

### dua borrow mutable

```rust
let mut v = vec![1, 2, 3];
let a = &mut v[0];
let b = &mut v[1]; // error[E0499]
*a += *b;
```

Perbaikan: salin dulu (`let b_nilai = v[1];`) atau pakai `split_at_mut`.

### trait bound tidak terpenuhi

```rust
#[derive(Debug)] struct A;        // belum ada PartialEq
assert_eq!(A, A);                 // error[E0277]
```

Perbaikan: `#[derive(Debug, PartialEq)]`.

### nilai dikembalikan dari loop

```rust
let x = for i in 0..3 { i };      // error: `for` bukan ekspresi bernilai
```

Perbaikan: gunakan `loop { break 3; }`, atau kumpulkan ke `Vec`.

### async tanpa runtime

```rust
fn main() { async { 1 }; }        // warning: unused implementor ... 
```

Perbaikan: `#[tokio::main] async fn main()` lalu `.await`.

## Tips debugging

1. **Baca pesan pertama saja**; error berikutnya sering efek domino.
2. Kecilkan masalah: komentari bagian yang tidak relevan sampai error hilang.
3. `cargo check` lebih cepat daripada `cargo build`; pakai saat iterasi.
4. Untuk trait bound yang rumit, tambahkan `#[axum::debug_handler]` (Axum) atau
   baca bagian `note:` yang menyebut tipe konkret.
5. `RUST_BACKTRACE=1` untuk panic runtime; `dbg!(x)` untuk melihat nilai
   (termasuk file dan baris).
6. `rustc --explain E0382` menampilkan penjelasan resmi + contoh.
7. Perhatikan kata "expected ... found ..." — itulah tipe yang sebenarnya.

## Ketika bingung

- Bandingkan dengan contoh di `rustc --explain <kode>`.
- Periksa versi crate di `Cargo.lock`; API bisa berubah antar versi mayor.
- Untuk error async/trait yang sangat panjang, coba sederhanakan menjadi fungsi
  non-async lebih dulu.
