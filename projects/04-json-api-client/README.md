# Proyek 4 — JSON API Client

**Tingkat:** Menengah · **Fase terkait:** 04, 05, 11, 12
**Bin:** `json-api-client` · **File:** [`src/main.rs`](src/main.rs)
**Butuh internet:** ya (default `https://api.github.com/repos/rust-lang/rust`).

## Masalah

Mengambil JSON dari API pihak ketiga, menampilkan sebagian field, dan tetap
"selamat" ketika API menghilangkan field atau membalas status non-2xx.

## Kebutuhan

1. URL dan timeout dari argumen (`--url`, `--timeout-ms`), bukan hardcode.
2. Periksa status **sebelum** mem-parsing; tampilkan potongan body saat error.
3. Struct respons hanya berisi field yang dipakai, semuanya `Option`/`default`
   agar field yang hilang tidak membuat parsing gagal.
4. `User-Agent` diset (banyak API menolaknya bila kosong).
5. `--mentah` untuk melihat body (dipotong) ketika debugging.
6. Exit code 1 untuk semua kegagalan; tidak ada `unwrap()` pada input jarak jauh.
7. Unit test: field hilang → `None`, tipe salah → error.

## Contoh keluaran

```text
$ cargo run -q --bin json-api-client -- --url https://api.github.com/repos/rust-lang/rust
url         : https://api.github.com/repos/rust-lang/rust
status      : 200 OK
ukuran body : 5123 byte
repo        : rust-lang/rust
deskripsi   : Empowering everyone to build reliable and efficient software.
bahasa      : Rust
bintang     : 100000
topik       : rust, compiler, language
```

Tanpa internet, program mencetak `error: request gagal (...)` dan keluar dengan
kode 1 — bukan panic.

## Langkah pengerjaan

1. Jalankan `curl -s <url> | head -c 400` untuk melihat bentuk JSON aslinya.
2. Tulis struct dengan **hanya** field yang kamu perlukan.
3. Tambahkan `#[serde(default)]` pada field koleksi.
4. Tambahkan penanganan status dan timeout.
5. Tambahkan test dengan string JSON literal — tidak perlu jaringan.

## Ekstensi

- Simpan hasil ke `~/.cache/json-api-client/<hash>.json` sebagai cache dengan TTL.
- Tambahkan `--jq <path>` sederhana (mis. `full_name`) dengan menelusuri
  `serde_json::Value`.
- Retry otomatis untuk 429/5xx dengan backoff (lihat `12-networking/examples/retry1.rs`).
- Bandingkan `reqwest` dengan `ureq` (blocking) untuk skrip sederhana.
