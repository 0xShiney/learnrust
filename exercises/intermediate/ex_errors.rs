//! # Latihan Intermediate 3 — Error handling
//!
//! **Tingkat:** Menengah · **Prasyarat:** fase 05
//! **Jalankan:** `cargo run --example ex_errors`
//! **Solusi:** `exercises/intermediate/solutions/ex_errors.rs`
//!
//! ## Tugas
//!
//! Validasi input pendaftaran:
//!
//! ```text
//! struct Pendaftaran { nama: String, umur: String, email: String }
//! ```
//!
//! 1. Buat `enum GalatDaftar { NamaKosong, UmurBukanAngka(String), UmurDiLuarBatas(u8), EmailTidakValid(String) }`
//!    dan implementasikan `Display` + `std::error::Error`.
//! 2. `validasi(p: &Pendaftaran) -> Result<PendaftaranValid, GalatDaftar>` dengan:
//!    - nama tidak boleh kosong setelah trim,
//!    - umur harus angka dan 13..=120,
//!    - email harus mengandung tepat satu `@` dan ada titik setelah `@`.
//! 3. `parse_banyak(daftar: &[Pendaftaran]) -> (Vec<PendaftaranValid>, Vec<GalatDaftar>)`
//!    — kumpulkan sukses dan gagal tanpa berhenti di error pertama.
//! 4. Cetak hasil untuk data uji di `main`.

#[derive(Debug)]
struct Pendaftaran {
    nama: String,
    umur: String,
    email: String,
}

#[derive(Debug)]
struct PendaftaranValid {
    nama: String,
    umur: u8,
    email: String,
}

#[derive(Debug)]
enum GalatDaftar {
    NamaKosong,
    UmurBukanAngka(String),
    UmurDiLuarBatas(u8),
    EmailTidakValid(String),
}

impl std::fmt::Display for GalatDaftar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Pesan dasar sudah disediakan; silakan perhalus sendiri.
        match self {
            GalatDaftar::NamaKosong => write!(f, "nama tidak boleh kosong"),
            GalatDaftar::UmurBukanAngka(v) => write!(f, "umur {v:?} bukan angka"),
            GalatDaftar::UmurDiLuarBatas(v) => write!(f, "umur {v} di luar batas"),
            GalatDaftar::EmailTidakValid(v) => write!(f, "email {v:?} tidak valid"),
        }
    }
}

impl std::error::Error for GalatDaftar {}

fn validasi(p: &Pendaftaran) -> Result<PendaftaranValid, GalatDaftar> {
    // TODO: pakai `?` untuk setiap langkah validasi.
    let _ = p;
    Err(GalatDaftar::NamaKosong)
}

fn parse_banyak(daftar: &[Pendaftaran]) -> (Vec<PendaftaranValid>, Vec<GalatDaftar>) {
    // TODO: partisi hasil menjadi (ok, err).
    let _ = daftar;
    (Vec::new(), Vec::new())
}

fn main() {
    let daftar = vec![
        Pendaftaran {
            nama: String::from("ani"),
            umur: String::from("20"),
            email: String::from("ani@contoh.id"),
        },
        Pendaftaran {
            nama: String::from("  "),
            umur: String::from("20"),
            email: String::from("x@y.id"),
        },
        Pendaftaran {
            nama: String::from("budi"),
            umur: String::from("dua puluh"),
            email: String::from("budi@contoh.id"),
        },
    ];

    // Pemakaian field struct (di stub, validasi belum diimplementasikan).
    for p in &daftar {
        println!("input: {} / {} / {}", p.nama, p.umur, p.email);
    }
    let contoh_valid = PendaftaranValid {
        nama: String::from("contoh"),
        umur: 20,
        email: String::from("contoh@mail.id"),
    };
    println!(
        "contoh valid: {} ({}) <{}>",
        contoh_valid.nama, contoh_valid.umur, contoh_valid.email
    );
    // Varian galat yang harus kamu hasilkan di `validasi`.
    let _varian_galat = [
        GalatDaftar::UmurBukanAngka(String::from("x")),
        GalatDaftar::UmurDiLuarBatas(200),
        GalatDaftar::EmailTidakValid(String::from("x@")),
    ];

    let (ok, gagal) = parse_banyak(&daftar);
    println!("valid: {}", ok.len());
    for g in &gagal {
        println!("gagal: {g}");
    }
    println!("satu validasi: {:?}", validasi(&daftar[1]).map(|v| v.nama));
}
