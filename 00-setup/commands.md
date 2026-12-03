# Referensi Perintah

Semua perintah dijalankan dari **root repository** (`rust-learning-lab/`).

## Menjalankan lesson

```bash
cargo run --example hello1          # compile + jalankan contoh hello1
cargo run --example tokio5          # lesson async nomor 5
cargo run --release --example perf1 # contoh benchmark butuh optimasi
cargo run                            # binary navigator repo ini
```

Nama example diturunkan dari nama file: `11-async-and-tokio/examples/tokio5.rs`
→ `tokio5`. Daftar lengkap: lihat `[[example]]` di `Cargo.toml` atau
`cargo run --example 2>/dev/null` (cetak daftar) — lebih praktis: baca README
tiap fase.

## Iterasi cepat

| Perintah | Fungsi | Kecepatan |
| --- | --- | --- |
| `cargo check` | type-check tanpa menghasilkan binary | tercepat |
| `cargo check --all-targets` | cek semua example, test, bin | cepat |
| `cargo build` | hasilkan binary debug | sedang |
| `cargo run --example x` | build + jalankan | sedang |
| `cargo build --release` | optimasi penuh | lambat |

## Kualitas kode

```bash
cargo fmt                 # rapikan semua file
cargo fmt --check         # gagal jika ada yang belum rapi (dipakai CI)
cargo clippy --all-targets --all-features -- -D warnings
cargo test                # unit + integration + doc test
cargo test --examples     # test yang berada di dalam file lesson
cargo test --doc          # doc test di src/lib.rs
cargo test nama_test      # filter berdasarkan nama
cargo test -- --nocapture # tampilkan output println! di dalam test
```

## Dokumentasi

```bash
cargo doc --no-deps --open
```

Membuka dokumentasi crate ini, termasuk komentar `//!` dan `///` yang kita tulis.

## Membuat proyek baru di luar repo ini

```bash
cargo new latihan --bin     # proyek binary
cargo new libku --lib       # proyek library
cargo init                  # inisialisasi di direktori yang sudah ada
```

## Manajemen dependency

```bash
cargo add serde --features derive
cargo add --dev pretty_assertions
cargo remove serde
cargo update                # perbarui ke versi kompatibel terbaru
cargo tree                  # lihat pohon dependency
cargo tree -i serde         # siapa yang memakai serde
```

## Informasi & diagnosa

```bash
cargo metadata --no-deps       # metadata package dalam JSON
cargo build --timings          # laporan waktu compile per crate
rustc --explain E0382          # penjelasan lengkap sebuah error code
rustc --version --verbose
rustup show                    # toolchain aktif
rustup target list --installed
```

## rustup

```bash
rustup update                    # memperbarui toolchain
rustup component add rustfmt     # pasang komponen
rustup toolchain install nightly # coba nightly (fitur eksperimental)
rustup override set nightly      # khusus direktori ini saja
rustup run nightly cargo build   # sekali jalan tanpa override
rustup default stable            # kembalikan ke stable
```

## Membersihkan ruang

```bash
cargo clean                  # hapus target/ (bisa puluhan GB)
du -sh target                # cek ukuran
cargo clean -p rust-learning-lab
```

## Variabel environment yang dipakai lesson

```bash
RUST_LOG=debug cargo run --example debug1     # atur level logging tracing
RUST_BACKTRACE=1 cargo run --example panic1   # backtrace lengkap saat panic
DATABASE_URL=postgres://lab:lab@localhost:5432/lab \
  cargo run --example postgres1               # lesson database
```
