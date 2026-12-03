# Anatomi Proyek Cargo

## Struktur minimal

```text
rust-learning-lab/
├── Cargo.toml      # manifest: metadata + dependency + target
├── Cargo.lock      # versi dependency yang terkunci (auto-generated)
├── build.rs        # build script (opsional)
├── rust-toolchain.toml
├── src/
│   ├── main.rs     # binary crate: entry point fn main
│   └── lib.rs      # library crate: API yang bisa dipakai crate lain
└── target/         # hasil build (di-ignore git)
```

Aturan yang dipegang Cargo:

- Satu package punya **paling banyak satu** `src/lib.rs`.
- `src/main.rs` adalah binary default.
- `src/bin/*.rs` → binary tambahan, satu file satu binary.
- `tests/*.rs` → integration test.
- `benches/*.rs` → benchmark.
- `examples/*.rs` → contoh yang bisa dijalankan.

Repo ini mematikan auto-discovery (`autoexamples = false`, dst.) karena lesson
disimpan di direktori per fase, lalu didaftarkan manual sebagai `[[example]]`
dengan `path` eksplisit. Hasilnya tetap: `cargo run --example tokio5`.

## `Cargo.toml` — bagian yang penting

```toml
[package]
name = "rust-learning-lab"   # nama package (crate id di crates.io)
version = "0.1.0"
edition = "2024"             # aturan bahasa; bukan versi compiler
rust-version = "1.85"        # MSRV: versi minimum yang didukung

[dependencies]               # dipakai kode produksi
serde = { version = "1", features = ["derive"] }

[dev-dependencies]           # hanya untuk test/example/bench
pretty_assertions = "1"

[profile.dev]                # pengaturan build debug
debug = 0

[[bin]]                      # target eksplisit
name = "cli-calculator"
path = "projects/01-cli-calculator/src/main.rs"
```

### Edition vs versi compiler

- **edition** (`2015`, `2018`, `2021`, `2024`) = paket aturan sintaks dan
  semantik. Edition 2024 membutuhkan Rust ≥ 1.85.
- **versi compiler** = toolchain yang terpasang (`rustc --version`).

Edition baru tidak merusak kode lama; setiap crate memilih edition-nya sendiri.

### Aturan versi (`"1.2"`, `"^1.2"`)

`"1.2"` berarti `>=1.2.0, <2.0.0` (kompatibel secara semver). Versi pasti yang
dipakai dicatat di `Cargo.lock`. Untuk repo aplikasi, **commit `Cargo.lock`**;
untuk library yang dipublikasikan biasanya tidak.

```bash
cargo update            # naikkan ke versi kompatibel terbaru
cargo update -p serde   # hanya satu crate
```

## `Cargo.lock`

File hasil generate yang mengunci versi **persis** semua dependency transitif.
Jangan diedit manual. Tujuannya reproducible build: mesin lain akan mendapat
pohon dependency yang sama.

## Target & nama example

Nama target adalah `name` di `[[example]]`, bukan nama file. Repo ini memakai
konvensi nama file yang deskriptif dan `name` yang sama dengan nama file supaya
`cargo run --example tokio5` mudah ditebak.

## Melihat apa yang Cargo pahami

```bash
cargo metadata --no-deps --format-version 1 | head -40
cargo tree --depth 1
```

## Kapan memakai workspace?

Satu package cocok untuk repo ini karena semua lesson berbagi dependency yang
sama. Workspace (`[workspace] members = [...]`) masuk akal bila:

- tiap anggota punya dependency atau profil build yang sangat berbeda,
- ada library internal yang dipakai beberapa binary secara independen,
- kamu ingin compile sebagian saja tanpa menyentuh sisanya.

Lesson modul & crate (`07-modules-and-crates`) membahas perbedaannya lebih
dalam, termasuk contoh layout workspace.
