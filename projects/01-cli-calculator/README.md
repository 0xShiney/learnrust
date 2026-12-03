# Proyek 1 — CLI Calculator

**Tingkat:** Menengah · **Fase terkait:** 01, 05, 06, 08
**Bin:** `cli-calculator` · **File:** [`src/main.rs`](src/main.rs)

## Masalah

Pengguna ingin menghitung ekspresi aritmetika dari terminal:

```bash
cargo run --bin cli-calculator -- "2 + 3 * (4 - 1)"
```

## Kebutuhan

1. Operator `+ - * /`, kurung, angka bulat, dan minus unary.
2. Prioritas operator benar: `2 + 3 * 4 = 14`, bukan 20.
3. Error **tanpa panic**: karakter asing, kurung tidak seimbang, pembagian nol,
   ekspresi tidak lengkap — masing-masing dengan pesan jelas dan exit code 1.
4. Ada unit test untuk tokenizer, prioritas, unary minus, dan error.
5. Argumen diambil lewat `clap` (bukan `std::env::args` mentah).

## Struktur yang dipakai

```text
Token enum  -> tokenize(&str) -> Vec<Token>
Parser      -> ekspresi() / suku() / faktor()   (recursive descent)
hitung()    -> Result<i64, Galat>
main()      -> clap + ExitCode
```

## Contoh keluaran

```text
$ cargo run -q --bin cli-calculator -- "2 + 3 * (4 - 1)"
2 + 3 * (4 - 1) = 11
$ cargo run -q --bin cli-calculator -- "10 / 0"
error: pembagian dengan nol
$ echo $?
1
```

## Cara mengerjakan (disarankan berurutan)

1. Tulis `tokenize` **tanpa** parser; buat unit test yang mencetak token.
2. Tambahkan `Parser` dengan hanya `+`/`-`; uji `1 + 2 - 3`.
3. Tambahkan `*` dan `/` dengan fungsi `suku` terpisah.
4. Tambahkan kurung dan minus unary.
5. Rapikan error; pastikan setiap cabang punya test.
6. Jalankan `cargo test --bin cli-calculator` dan
   `cargo clippy --bin cli-calculator -- -D warnings`.

## Ekstensi

- Dukungan bilangan desimal (`f64`) dan operator pangkat `^`.
- Variabel (`x = 3` lalu `x * 2`) memakai `HashMap<String, i64>`.
- Mode REPL interaktif dengan `std::io::stdin().lines()`.
- Konversi ke f64 dan bandingkan; jelaskan mengapa `0.1 + 0.2 != 0.3`.
