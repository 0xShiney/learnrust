//! # Lesson 05.03 — Error type kustom
//!
//! **Difficulty:** Menengah–Lanjutan · **Fase:** 05-error-handling
//! **Konsep:** enum error, `Display`, `std::error::Error`, `source`, konversi `From`
//! **Prasyarat:** `question1`
//! **Jalankan:** `cargo run --example custom_error1`
//! **Hasil belajar:** kamu bisa membuat error type yang bisa dibedakan pemanggil
//! (bukan sekadar `String`), dan merangkai rantai penyebab error.
//!
//! ## Penjelasan
//!
//! Error berupa `String` mudah dibuat tapi miskin informasi: pemanggil tidak
//! bisa membedakan "file tidak ada" dari "permission denied" tanpa mem-parsing
//! teks. Error berupa **enum** memberi setiap kasus kegagalan sebuah tipe.
//!
//! Tiga trait membuat error enum terasa seperti error standar:
//!
//! 1. `Debug` — untuk `{:?}` dan `unwrap()`.
//! 2. `Display` — pesan untuk pengguna akhir.
//! 3. `std::error::Error` — menandai bahwa tipe ini adalah error; memberi
//!    `source()` untuk rantai penyebab, dan membuatnya bisa dipakai sebagai
//!    `Box<dyn Error>`.
//!
//! Simpan error asli di field `#[source]` supaya rantai penyebab tidak hilang:
//!
//! ```text
//! KonfigurasiBermasalah { path: PathBuf, source: io::Error }
//! ```
//!
//! Konversi implisit lewat `impl From<io::Error> for ErrorApp` membuat `?`
//! bekerja tanpa `map_err` di setiap pemanggilan.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! baca Cargo.toml : Ok (<jumlah byte>)
//! pesan           : tidak ditemukan: /tmp/pasti-tidak-ada-xyz
//! source io?      : true
//! source file?    : false
//! kode            : 2
//! tidak valid     : nilai tidak valid: "abc" (bukan angka)
//! boxed           : tidak ditemukan: x
//!
//! `Ok (<jumlah byte>)` bisa berbeda karena panjang `Cargo.toml` berubah.
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `impl std::error::Error for ErrorApp {}` lalu coba
//!    `Box<dyn std::error::Error>`. Error `E0277` menjelaskan tipe tidak memenuhi
//!    bound. Ini bukti bahwa `Error` adalah syarat untuk error generik.
//! 2. Tambahkan varian `TerlaluBesar { ukuran: usize }` dan pastikan `Display`
//!    menanganinya — lupa satu varian pada `match` akan ditolak compiler.
//! 3. Cetak `err.source().is_some()` untuk error yang dibuat dari
//!    `io::Error::new(...)` untuk melihat efek `#[source]`.
//!
//! ## Latihan
//!
//! Buat `enum ErrorKonfigurasi { Hilang, FormatSalah { baris: usize }, TidakDidukung(String) }`
//! beserta `Display` dan implementasikan parsing file konfigurasi sederhana
//! yang mengembalikan error tersebut.
//!
//! ## Kesalahan umum
//!
//! Membuat `impl From<String> for ErrorApp`. Terlihat praktis, tapi menghapus
//! informasi: semua error teks menjadi satu varian yang sama. Lebih baik buat
//! varian eksplisit, atau gunakan `anyhow` di level aplikasi (lesson berikutnya).

use std::error::Error;
use std::fmt;
use std::io;

/// Error aplikasi: setiap varian mewakili satu penyebab yang berbeda.
#[derive(Debug)]
enum ErrorApp {
    TidakDitemukan {
        path: String,
    },
    TidakValid {
        nilai: String,
        alasan: &'static str,
    },
    Io {
        operasi: &'static str,
        // `#[source]` dipakai oleh `thiserror`; untuk manual, cukup kita
        // implementasikan `source()` secara eksplisit.
        asal: io::Error,
    },
}

impl fmt::Display for ErrorApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorApp::TidakDitemukan { path } => write!(f, "tidak ditemukan: {path}"),
            ErrorApp::TidakValid { nilai, alasan } => {
                write!(f, "nilai tidak valid: {nilai:?} ({alasan})")
            }
            ErrorApp::Io { operasi, .. } => write!(f, "operasi I/O gagal: {operasi}"),
        }
    }
}

impl Error for ErrorApp {
    /// `source` mengembalikan penyebab di lapisan bawah (rantai error).
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ErrorApp::Io { asal, .. } => Some(asal),
            _ => None,
        }
    }
}

/// Konversi supaya operator `?` bisa dipakai pada `io::Result`.
impl From<io::Error> for ErrorApp {
    fn from(asal: io::Error) -> Self {
        ErrorApp::Io {
            operasi: "io",
            asal,
        }
    }
}

impl ErrorApp {
    /// Kode keluar untuk CLI (konvensi: 0 sukses, non-nol gagal).
    fn kode(&self) -> i32 {
        match self {
            ErrorApp::TidakDitemukan { .. } => 2,
            ErrorApp::TidakValid { .. } => 3,
            ErrorApp::Io { .. } => 4,
        }
    }
}

fn baca(path: &str) -> Result<String, ErrorApp> {
    // Contoh: file yang tidak ada dianggap "tidak ditemukan".
    if !std::path::Path::new(path).exists() {
        return Err(ErrorApp::TidakDitemukan {
            path: path.to_string(),
        });
    }
    // Di sini `?` memakai impl From<io::Error>.
    let isi = std::fs::read_to_string(path)?;
    Ok(isi)
}

fn parse_angka(nilai: &str) -> Result<i32, ErrorApp> {
    nilai
        .trim()
        .parse::<i32>()
        .map_err(|_| ErrorApp::TidakValid {
            nilai: nilai.to_string(),
            alasan: "bukan angka",
        })
}

fn main() {
    // File yang pasti ada di root repo saat `cargo run` dijalankan.
    match baca("Cargo.toml") {
        Ok(isi) => println!("baca Cargo.toml : Ok ({} byte)", isi.len()),
        Err(e) => println!("baca Cargo.toml : Err({e})"),
    }

    let e = baca("/tmp/pasti-tidak-ada-xyz").unwrap_err();
    println!("pesan           : {e}");
    println!("source file?    : {}", e.source().is_some());
    println!("kode            : {}", e.kode());

    // Error dari `io::Error` menyimpan sumbernya, jadi `source()` ada isinya.
    let io_err: ErrorApp = io::Error::new(io::ErrorKind::PermissionDenied, "ditolak").into();
    println!("source io?      : {}", io_err.source().is_some());

    let e2 = parse_angka("abc").unwrap_err();
    println!("tidak valid     : {e2}");

    // Error bisa dipakai sebagai trait object.
    let boxed: Box<dyn Error> = Box::new(ErrorApp::TidakDitemukan {
        path: String::from("x"),
    });
    println!("boxed               : {boxed}");
}
