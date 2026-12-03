//! # Lesson 15.03 — Build script (`build.rs`)
//!
//! **Difficulty:** Menengah–Lanjutan · **Fase:** 15-advanced-rust
//! **Konsep:** `build.rs`, `cargo:rustc-env`, `rerun-if-changed`, `OUT_DIR`
//! **Prasyarat:** fase 07 (cargo), `macros1`
//! **Jalankan:** `cargo run --example build1`
//! **Hasil belajar:** kamu bisa memakai build script untuk menyuntikkan informasi
//! saat compile dan memahami kapan ia dijalankan ulang.
//!
//! ## Penjelasan
//!
//! `build.rs` di root package dijalankan Cargo **sebelum** crate dikompilasi. Ia
//! adalah program Rust biasa (dikompilasi dengan host, bukan target) yang
//! berkomunikasi dengan Cargo lewat **stdout**:
//!
//! | Baris output | Arti |
//! | --- | --- |
//! | `cargo:rustc-env=KEY=VALUE` | set env var yang dibaca `env!("KEY")` |
//! | `cargo:rerun-if-changed=PATH` | jalankan ulang bila file ini berubah |
//! | `cargo:rerun-if-env-changed=VAR` | jalankan ulang bila env ini berubah |
//! | `cargo:rustc-link-lib=foo` | tautkan library native |
//! | `cargo:warning=pesan` | tampilkan peringatan saat build |
//!
//! Build script repo ini ada di [`../../build.rs`](../../build.rs) dan mengeset
//! `LAB_PHASE_COUNT=15`. Perhatikan: `LAB_PHASE_COUNT` **bukan** environment
//! variable runtime — ia dibaca saat compile lewat `env!(...)`.
//!
//! Kapan dipakai?
//!
//! - meng-generate kode (mis. dari `.proto` atau skema),
//! - menautkan library C (`*-sys` crate),
//! - menyuntikkan versi commit/build time,
//! - menyalin aset ke `OUT_DIR`.
//!
//! Biaya: build script menambah waktu `cargo build` (dan disimpan di
//! `target/debug/build/...`). Jangan menambahkan satu tanpa alasan.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! LAB_PHASE_COUNT (compile-time) : 15
//! CARGO_PKG_VERSION              : 0.1.0
//! PROFILE                        : debug
//! LAB_STRICT (opsional)          : tidak diset
//! LAB_PHASE_COUNT (runtime)      : 15
//! target dir                     : <path repo>/target
//! ```
//!
//! `PROFILE` bernilai `release` bila kamu menjalankan `cargo run --release`.
//!
//! **Catatan penting** tentang baris `LAB_PHASE_COUNT (runtime)`: saat dijalankan
//! lewat `cargo run`, Cargo ikut meneruskan variabel dari build script ke proses
//! anak, jadi nilainya terlihat. Jalankan binary-nya langsung untuk melihat
//! perbedaan sebenarnya:
//!
//! ```bash
//! ./target/debug/examples/build1     # (runtime) : tidak ada
//! ```
//!
//! ## Eksperimen
//!
//! 1. Jalankan `LAB_STRICT=1 cargo run --example build1` (perhatikan: env var
//!    dibaca build script saat **compile**, jadi butuh `touch build.rs` atau
//!    `cargo clean -p rust-learning-lab` agar build script dijalankan ulang).
//! 2. Cetak `std::env::var("LAB_PHASE_COUNT")` saat runtime dan amati bahwa ia
//!    **tidak ada** — berbeda dengan `env!` compile-time.
//! 3. Ganti `LAB_PHASE_COUNT=15` menjadi 16 di `build.rs`, jalankan ulang, dan
//!    lihat nilainya berubah tanpa menyentuh file ini.
//!
//! ## Latihan
//!
//! Tambahkan ke `build.rs` perintah untuk menghasilkan file
//! `$OUT_DIR/build_info.rs` berisi `pub const BUILD_TIME: &str = "...";` lalu
//! gunakan dengan `include!(concat!(env!("OUT_DIR"), "/build_info.rs"))`.
//!
//! ## Kesalahan umum
//!
//! Membaca `env!("KEY")` untuk variabel yang hanya ada saat **runtime**. Hasilnya
//! error compile: `environment variable 'KEY' not defined at compile time`.
//! Untuk nilai runtime gunakan `std::env::var`. Kesalahan kedua: lupa
//! `rerun-if-changed`, sehingga perubahan file sumber build tidak memicu rebuild
//! dan hasilnya membingungkan.

fn main() {
    // `env!` membaca nilai saat compile, termasuk yang disuntikkan build script.
    let fase: u32 = env!("LAB_PHASE_COUNT").parse().unwrap_or(0);
    println!("LAB_PHASE_COUNT (compile-time) : {fase}");

    println!(
        "CARGO_PKG_VERSION              : {}",
        env!("CARGO_PKG_VERSION")
    );
    // `PROFILE` hanya tersedia untuk build script; di kode biasa gunakan
    // `cfg!(debug_assertions)` untuk membedakan debug dan release.
    let mode = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!("PROFILE                        : {mode}");

    // Nilai opsional dari build script: dibaca dengan option_env! agar tidak
    // gagal compile bila tidak diset.
    match option_env!("LAB_STRICT") {
        Some(v) => println!("LAB_STRICT (opsional)          : {v}"),
        None => println!("LAB_STRICT (opsional)          : tidak diset"),
    }

    // Sebaliknya, `std::env` membaca environment saat program berjalan.
    // `cargo run` meneruskan variabel build script ke proses anak, sedangkan
    // menjalankan binary langsung tidak (lihat catatan di doc atas).
    match std::env::var("LAB_PHASE_COUNT") {
        Ok(v) => println!("LAB_PHASE_COUNT (runtime)      : {v}"),
        Err(_) => println!("LAB_PHASE_COUNT (runtime)      : tidak ada"),
    }

    // `CARGO_MANIFEST_DIR` menunjuk direktori Cargo.toml, berguna untuk aset.
    let manifest = env!("CARGO_MANIFEST_DIR");
    println!("target dir                     : {manifest}/target");
}
