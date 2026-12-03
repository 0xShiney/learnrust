//! # Lesson 05.04 — `anyhow` vs `thiserror`
//!
//! **Difficulty:** Menengah–Lanjutan · **Fase:** 05-error-handling
//! **Konsep:** error crate ekosistem, `context`, kapan memilih yang mana
//! **Prasyarat:** `custom_error1`
//! **Jalankan:** `cargo run --example anyhow_thiserror1`
//! **Hasil belajar:** kamu bisa memilih crate error yang tepat dan menambahkan
//! konteks pada error tanpa kehilangan penyebab aslinya.
//!
//! ## Penjelasan
//!
//! Keduanya menyelesaikan masalah yang berbeda:
//!
//! **`thiserror`** — untuk **library**. Membuat error enum dengan `Display` dan
//! `Error` secara otomatis, sehingga pemanggil bisa `match` pada variannya.
//! Error type tetap konkret dan tidak menambah tipe baru di signature publik.
//!
//! **`anyhow`** — untuk **aplikasi/binari**. Semua error menjadi
//! `anyhow::Error` (satu tipe), mudah ditambahkan konteks (`.context("...")`),
//! dan bisa dicetak lengkap dengan rantai penyebab (`{:#}`). Tidak cocok untuk
//! library karena pemanggil kehilangan kemampuan mencocokkan jenis error.
//!
//! Aturan sederhana:
//!
//! | Kode kamu | Pakai |
//! | --- | --- |
//! | library yang dipakai orang lain | `thiserror` |
//! | binary / aplikasi akhir | `anyhow` |
//! | library kecil yang punya satu error enum | `thiserror` atau manual |
//!
//! Keduanya bisa dipakai bersama: library memakai `thiserror`, aplikasi memakai
//! `anyhow` dan menambahkan konteks saat memanggil library.
//!
//! Jangan lupa: keduanya **opsional**. Standard library sudah cukup untuk banyak
//! kasus, dan fase ini memperkenalkannya setelah kamu paham `Result` manual.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! --- thiserror (library) ---
//! match varian : Config("file kosong")
//! display      : konfigurasi tidak valid: file kosong (path: lab.toml)
//! --- anyhow (aplikasi) ---
//! error lengkap: gagal membaca lab.toml: file kosong
//! rantai       : 2 lapisan
//! buatan       : nilai -1 tidak boleh negatif
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `#[error("...")]` pada varian `Config` dengan teks lain dan lihat
//!    output `display` berubah tanpa menyentuh `Display` manual.
//! 2. Hapus `.context(...)` pada `jalankan` dan bandingkan pesan error — konteks
//!    "gagal membaca lab.toml" hilang, menyisakan "file kosong".
//! 3. Ubah return type `jalankan` menjadi `Result<(), AppError>` (thiserror) dan
//!    perhatikan bahwa `?` pada `anyhow` error tidak bisa dikonversi otomatis.
//!
//! ## Latihan
//!
//! Buat library kecil dengan `thiserror` (`enum StoreError { NotFound(u64), Io(String) }`),
//! lalu buat binary yang memakainya dengan `anyhow::Result` dan menambahkan
//! konteks "saat menyimpan item 42".
//!
//! ## Kesalahan umum
//!
//! Memakai `anyhow::Result` sebagai return type fungsi **publik** library.
//! Pemanggil tidak bisa lagi membedakan error tanpa downcast string-based, dan
//! kamu mengikat mereka ke versi `anyhow` tertentu. Untuk API publik, tipe error
//! konkret lebih baik.

use anyhow::{Context, Result as AnyResult, anyhow};
use thiserror::Error;

/// Error library: pemanggil bisa `match` pada variannya.
#[derive(Debug, Error)]
enum ConfigError {
    #[error("konfigurasi tidak valid: {pesan} (path: {path})")]
    Config { path: String, pesan: String },

    #[error("field wajib hilang: {0}")]
    MissingField(&'static str),
}

/// Fungsi library mengembalikan tipe error konkret.
fn muat_config(isi: &str, path: &str) -> Result<(), ConfigError> {
    if isi.trim().is_empty() {
        return Err(ConfigError::Config {
            path: path.to_string(),
            pesan: String::from("file kosong"),
        });
    }
    if !isi.contains('=') {
        return Err(ConfigError::MissingField("key=value"));
    }
    Ok(())
}

/// Fungsi aplikasi: error type tunggal + konteks.
fn jalankan(path: &str) -> AnyResult<()> {
    let isi = ""; // simulasi file kosong
    muat_config(isi, path)
        // `context` menambahkan lapisan penjelasan tanpa menghapus error asli.
        .with_context(|| format!("gagal membaca {path}"))?;
    Ok(())
}

fn main() {
    println!("--- thiserror (library) ---");
    let err = muat_config("  ", "lab.toml").unwrap_err();
    // Bisa dicocokkan per varian: inilah keunggulan error enum.
    match &err {
        ConfigError::Config { pesan, .. } => println!("match varian : Config({pesan:?})"),
        ConfigError::MissingField(f) => println!("match varian : MissingField({f})"),
    }
    println!("display      : {err}");

    println!("--- anyhow (aplikasi) ---");
    match jalankan("lab.toml") {
        Ok(()) => println!("berhasil"),
        Err(e) => {
            // `{:#}` mencetak rantai error dalam satu baris.
            println!("error lengkap: {e:#}");
            // `chain()` mengiterasi semua lapisan penyebab.
            println!("rantai       : {} lapisan", e.chain().count());
        }
    }

    // Membuat anyhow error secara langsung, mis. untuk validasi.
    let langsung = anyhow!("nilai {} tidak boleh negatif", -1);
    println!("buatan       : {langsung}");
}
