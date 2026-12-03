//! Build script crate latihan.
//!
//! File `build.rs` di root package dijalankan Cargo **sebelum** kode dikompilasi.
//! Ini dipakai untuk meng-generate kode, mengatur link, atau menyuntikkan
//! environment variable saat compile-time.
//!
//! Lesson yang membahas file ini: `15-advanced-rust/examples/build1.rs`.

use std::env;

fn main() {
    // Cargo otomatis menjalankan ulang build script jika isi file ini berubah,
    // tapi file lain (mis. manifest versi) perlu didaftarkan manual.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=VERSION");

    // Nilai ini tersedia di kode lewat `env!("LAB_PHASE_COUNT")`.
    println!("cargo:rustc-env=LAB_PHASE_COUNT=15");

    // Contoh membaca konfigurasi saat build tanpa mengubah kode sumber.
    if env::var("LAB_STRICT").is_ok() {
        println!("cargo:rustc-env=LAB_STRICT=1");
    }
}
