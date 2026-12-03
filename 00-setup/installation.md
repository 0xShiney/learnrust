# Instalasi Rust

## 1. `rustup` — satu-satunya alat yang perlu dipasang manual

`rustup` adalah *toolchain installer*. Ia yang mengurus versi compiler,
komponen (`rustfmt`, `clippy`), dan target kompilasi.

### Linux / macOS

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Pilih opsi **1) Proceed with standard installation**. Setelah selesai:

```bash
source "$HOME/.cargo/env"   # atau buka terminal baru
```

### Windows

Unduh `rustup-init.exe` dari <https://rustup.rs> lalu jalankan. Pada installer,
pilih opsi yang membutuhkan **MSVC build tools** (paling umum), atau ikuti
instruksi untuk memasang Visual Studio Build Tools lebih dulu.

### Verifikasi

```bash
rustc --version
cargo --version
rustup show
```

Edition 2024 (dipakai repo ini) membutuhkan Rust **1.85 atau lebih baru**.

## 2. Komponen yang dipakai repo ini

```bash
rustup component add rustfmt clippy
```

- `rustfmt` — merapikan format kode (`cargo fmt`).
- `clippy` — linter dengan ratusan aturan idiomatik (`cargo clippy`).

Repo ini punya `rust-toolchain.toml`, sehingga `rustup` otomatis memakai
toolchain `stable` beserta dua komponen di atas saat kamu berada di direktori
repo.

## 3. Editor

Editor apa pun boleh, tapi pengalaman terbaik didapat dari **VS Code + Rust
Analyzer**:

1. Pasang extension `rust-analyzer` (publisher: The Rust Programming Language).
2. Buka folder repository ini (bukan satu file).
3. Ikuti progress bar "rust-analyzer: fetching" sampai selesai pada pemakaian
   pertama.
4. Cek: buka `01-fundamentals/examples/hello1.rs`, ketik `println!` dan lihat
   apakah inline diagnostics + autocomplete muncul.

Fitur Rust Analyzer yang wajib kamu pakai:

| Aksi | Shortcut (VS Code) |
| --- | --- |
| Go to definition | `F12` |
| Find references | `Shift+F12` |
| Lihat tipe hasil inference | hover pada variabel |
| Inlay hints tipe & lifetime | aktifkan `rust-analyzer.inlayHints` |
| Quick fix (import, rename) | `Ctrl+.` |
| Lihat error pertama | panel Problems |

Alternatif: JetBrains RustRover / IntelliJ + plugin Rust, atau Neovim + `rust-analyzer`
lewat `rustup component add rust-analyzer`.

## 4. Debugging dasar

### Cara paling cepat: `dbg!`

```rust
let total = 1 + 2;
dbg!(total); // mencetak: [src/main.rs:2:5] total = 3
```

`dbg!` mencetak ekspresi, file, dan baris, lalu **mengembalikan nilai aslinya**,
jadi bisa disisipkan di tengah ekspresi.

### Cara standar: `lldb` / `gdb`

```bash
# Linux, memakai gdb
cargo build
gdb target/debug/hello1
# di dalam gdb: break main -> run
```

Untuk pengalaman GUI, gunakan extension `CodeLLDB` di VS Code lalu tekan `F5`
pada file contoh. Build debug sudah menyertakan symbol karena profil `dev`
memakai `debug = 0` **hanya** untuk menghemat disk di repo ini — ubah ke
`debug = 2` di `Cargo.toml` bila kamu ingin inspect variable saat debugging.

## 5. Jika ada masalah

| Gejala | Penyebab umum | Solusi |
| --- | --- | --- |
| `command not found: cargo` | `~/.cargo/bin` belum di `PATH` | `source "$HOME/.cargo/env"` |
| `linker 'cc' not found` (Linux) | tidak ada build tools | `sudo apt install build-essential` |
| `linking with 'link.exe' failed` (Windows) | MSVC build tools belum ada | jalankan ulang `rustup-init.exe` |
| `error: edition 2024 is unstable` | Rust terlalu lama | `rustup update stable` |
| Compile sangat lambat | pakai `cargo check` saat iterasi | lihat `commands.md` |
| `Blocking waiting for file lock` | ada proses cargo lain | tutup proses tersebut, jangan hapus lock manual |

Selanjutnya: [`commands.md`](commands.md).
