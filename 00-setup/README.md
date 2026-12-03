# Fase 00 — Setup dan Tooling

Fase ini tidak berisi lesson Rust, tapi **wajib** diselesaikan sebelum fase 01.
Isinya: memasang compiler, mengenal `cargo`, dan membiasakan diri membaca pesan
compiler.

| File | Isi |
| --- | --- |
| [`installation.md`](installation.md) | Pasang Rust lewat `rustup`, cek versi, pasang editor support |
| [`commands.md`](commands.md) | Referensi perintah `cargo`, `rustc`, `rustup`, `rustfmt`, `clippy` |
| [`cargo-anatomy.md`](cargo-anatomy.md) | Isi `Cargo.toml`, `Cargo.lock`, dan struktur direktori |

## Checklist fase ini

- [ ] `rustc --version` menampilkan versi (minimal 1.85 untuk edition 2024)
- [ ] `cargo --version` berjalan
- [ ] `cargo fmt --version` dan `cargo clippy --version` berjalan
- [ ] Rust Analyzer aktif di editor (autocomplete + inline error muncul)
- [ ] `cargo run` di repo ini mencetak daftar fase
- [ ] `cargo run --example hello1` mencetak `Halo, Rust!`

## Kenapa Rust?

Rust adalah bahasa sistem yang menggabungkan performa setara C/C++ dengan
keamanan memori tanpa garbage collector. Yang membedakannya:

- **Ownership & borrowing** — memori dikelola saat compile-time, tanpa GC dan
  tanpa `free()` manual.
- **Zero-cost abstraction** — iterator, generic, dan trait dikompilasi menjadi
  kode secepat versi manualnya.
- **Error handling eksplisit** — `Option` dan `Result` membuat "lupa menangani
  error" menjadi error kompilasi.
- **Fearless concurrency** — compiler menolak data race pada level tipe.

Cocok dipakai untuk: CLI tool, backend service, layanan jaringan, embedded,
WebAssembly, dan komponen yang butuh prediktabilitas performa.

Tidak cocok dipakai sebagai: pilihan pertama untuk skrip sekali pakai (lebih
cepat memakai Python), atau prototipe yang butuh iterasi super cepat tanpa
memikirkan ownership.

## Setelah setup

Lanjut ke [`../01-fundamentals/README.md`](../01-fundamentals/README.md).
