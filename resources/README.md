# Resources

Materi referensi pendamping, bukan lesson. Baca saat butuh, bukan dari awal
sampai akhir.

| Berkas | Isi | Kapan dipakai |
| --- | --- | --- |
| [`rust-cheatsheet.md`](rust-cheatsheet.md) | sintaks ringkas: tipe, kontrol alur, trait, iterator, async, cargo | saat lupa sintaks |
| [`compiler-errors.md`](compiler-errors.md) | cara membaca error, kode error umum, perbaikan | saat compiler "marah" |
| [`glossary.md`](glossary.md) | istilah Rust A–Z | saat istilah baru muncul |

## Dokumentasi resmi (otoritatif)

- **The Rust Programming Language** — <https://doc.rust-lang.org/book/>
  Buku utama; bab 4 (ownership), 10 (generic/lifetime), 13 (iterator/closure),
  16 (concurrency), 17 (async) adalah yang paling sering dirujuk.
- **Rust by Example** — <https://doc.rust-lang.org/rust-by-example/>
  Contoh yang bisa dijalankan.
- **The Rust Reference** — <https://doc.rust-lang.org/reference/>
  Spesifikasi bahasa; dipakai saat perilaku tepatnya penting.
- **std API docs** — <https://doc.rust-lang.org/std/>
  Cari tipe/method; baca bagian "Panics" dan "Examples".
- **Rustonomicon** — <https://doc.rust-lang.org/nomicon/>
  Untuk `unsafe`; bab "Data Layout" relevan dengan lesson FFI.
- **The Async Book** — <https://rust-lang.github.io/async-book/>
  Future, executor, `Pin`.
- **Rust API Guidelines** — <https://rust-lang.github.io/api-guidelines/>
  Konvensi penamaan dan desain API.
- **Cargo Book** — <https://doc.rust-lang.org/cargo/>
  Fitur, workspace, build script, profil.

## Dokumentasi crate yang dipakai repo ini

- Tokio — <https://docs.rs/tokio> (tutorial: <https://tokio.rs/tokio/tutorial>)
- Axum — <https://docs.rs/axum> (contoh resmi: <https://github.com/tokio-rs/axum/tree/main/examples>)
- Serde — <https://serde.rs/>
- sqlx — <https://docs.rs/sqlx>
- reqwest — <https://docs.rs/reqwest>
- clap — <https://docs.rs/clap>
- tracing — <https://docs.rs/tracing>

## Alat yang layak dipasang

```bash
rustup component add clippy rustfmt
cargo install cargo-watch      # jalankan ulang test saat berkas berubah
cargo install cargo-expand     # lihat hasil ekspansi macro
cargo install cargo-audit      # cek vulnerability dependency
rustup component add miri --toolchain nightly   # deteksi UB
```

## Sumber belajar lanjutan

- **Rust for Rustaceans** (Jon Gjengset) — untuk level menengah-lanjutan.
- **Programming Rust** (Blandy, Orendorff, Tindall) — referensi mendalam.
- **Comprehensive Rust** (Google) — <https://google.github.io/comprehensive-rust/>
- **Rust Design Patterns** — <https://rust-unofficial.github.io/patterns/>
- **This Week in Rust** — <https://this-week-in-rust.org/> untuk kabar ekosistem.

## Catatan tentang tutorial di internet

Banyak tutorial masih memakai Axum 0.7 (`/:id`), Tokio 0.x, atau edition 2018.
Selalu periksa versi di `Cargo.toml`/`Cargo.lock` proyekmu dan baca dokumen
`docs.rs` untuk versi tersebut (`docs.rs/axum/0.8.4/...`).
