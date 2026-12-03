# Proyek 3 — Word Counter

**Tingkat:** Pemula–Menengah · **Fase terkait:** 03, 05, 08
**Bin:** `word-counter` · **File:** [`src/main.rs`](src/main.rs)

## Masalah

Menghitung kata paling sering muncul dalam sebuah berkas atau dari stdin.

## Kebutuhan

1. Baca berkas dari argumen atau stdin bila argumen kosong.
2. Pisahkan kata berdasarkan karakter alfanumerik; huruf besar/kecil dianggap
   sama (`Halo` = `halo`).
3. Tampilkan total kata, jumlah kata unik, dan N kata teratas (default 10).
4. Urutan deterministik: jumlah menurun, lalu abjad menaik untuk jumlah sama.
5. Opsi `--tanpa-stopword` membuang kata umum (daftar di `STOPWORD`).
6. Unit test: pemisahan tanda baca, frekuensi, stopword, dan stabilitas urutan.

## Contoh keluaran

```text
$ echo "halo dunia halo" | cargo run -q --bin word-counter
total kata   : 3
kata unik    : 2

halo                    2 ##
dunia                   1 #
```

## Langkah pengerjaan

1. Tulis `kata_kata()` + test-nya (tanpa IO).
2. Tambahkan `hitung()` dengan `HashMap::entry`.
3. Tambahkan `teratas()` dengan `sort_by` dan `then_with`.
4. Tambahkan pembacaan berkas/stdin dan exit code.
5. Jalankan pada berkas besar (mis. `README.md` repo) dan cek waktunya.

## Ekstensi

- Hitung bigram (`"halo dunia"`) memakai `HashMap<(String, String), usize>`.
- Tambahkan `--json` dengan `serde_json`.
- Baca dari banyak berkas sekaligus dan gabungkan hasilnya.
- Bandingkan `HashMap` biasa dengan `BTreeMap` untuk output yang otomatis
  terurut, lalu ukur biayanya.
