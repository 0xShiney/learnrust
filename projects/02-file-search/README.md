# Proyek 2 — File Search

**Tingkat:** Menengah · **Fase terkait:** 03, 05, 07, 08, 12
**Bin:** `file-search` · **File:** [`src/main.rs`](src/main.rs)

## Masalah

Mencari potongan teks di seluruh berkas sebuah proyek, tanpa `grep`, dan tanpa
crash saat menemukan berkas biner atau direktori tanpa izin.

## Kebutuhan

1. Rekursif, melewati direktori berat (`target`, `.git`, `node_modules`) dan
   berkas/direktori tersembunyi.
2. Cetak `path:baris:isi` dan batasi hasil (`--maks`, default 100).
3. Opsi `-i/--abaikan-besar-kecil`.
4. Berkas yang gagal dibaca (biner/izin) dilewati tanpa panic, jumlahnya
   dilaporkan.
5. Exit code 0 bila ada hasil, 1 bila tidak ada atau argumen salah.
6. Unit test untuk fungsi pencocokan dan satu test integrasi kecil di direktori
   sementara.

## Contoh keluaran

```text
$ cargo run -q --bin file-search -- "fn main" 02-ownership-and-borrowing --maks 2
02-ownership-and-borrowing/examples/borrowing1.rs:88:fn main() {
02-ownership-and-borrowing/examples/borrowing2.rs:74:fn main() {
2 hasil di 02-ownership-and-borrowing (7 berkas dipindai, 0 dilewati karena bukan teks)
```

## Langkah pengerjaan

1. Baca argumen dengan `clap`; validasi direktori.
2. Implementasikan `cocok()` dan test-nya dulu (tanpa filesystem).
3. Tambahkan `telusuri()` rekursif dengan `read_dir` + `Vec<PathBuf>` yang
   di-sort agar output deterministik.
4. Tambahkan statistik dan exit code.
5. Uji pada direktori sementara di dalam `#[cfg(test)]`.

## Ekstensi

- Dukung glob (`*.rs`) memakai crate `glob` atau `ignore`.
- Tambahkan mode regex dengan crate `regex`, dan jelaskan biaya kompilasi regex.
- Tambahkan `--json` yang mencetak hasil sebagai array JSON.
- Bandingkan kecepatan versi single-thread dengan versi `std::thread` +
  channel; ukur sebelum menyimpulkan.
