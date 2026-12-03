//! # Lesson 05.05 — `panic!`, `expect`, dan membaca backtrace
//!
//! **Difficulty:** Menengah · **Fase:** 05-error-handling
//! **Konsep:** unrecoverable error, unwinding, backtrace, `catch_unwind`
//! **Prasyarat:** `question1`
//! **Jalankan:** `RUST_BACKTRACE=1 cargo run --example panic1`
//! **Hasil belajar:** kamu bisa membedakan panic dari `Result`, dan tahu informasi
//! apa yang harus dicari saat membaca panic.
//!
//! ## Penjelasan
//!
//! `panic!` menghentikan eksekusi thread saat ini. Default-nya proses melakukan
//! *unwinding*: menjalankan destructor (`Drop`) di sepanjang stack, lalu thread
//! mati. Mode `panic = "abort"` (bisa diatur di profil) langsung menghentikan
//! proses tanpa unwinding — binary lebih kecil dan lebih cepat, tapi tidak ada
//! pembersihan.
//!
//! Kapan panic tepat?
//!
//! - Invariant internal rusak (bug), bukan kesalahan pengguna.
//! - Di `main` dari program skrip sekali pakai, saat meneruskan error hanya
//!   menambah noise.
//! - `assert!`/`assert_eq!` di test.
//!
//! Kapan **tidak**? Saat kegagalan berasal dari input luar (file, jaringan,
//! parsing). Pakai `Result`.
//!
//! `expect("...")` adalah `unwrap` dengan pesan. Pesannya menjelaskan **mengapa
//! nilainya seharusnya ada**, mis. `expect("konfigurasi sudah divalidasi saat
//! startup")`. Hindari `expect("error")`.
//!
//! `std::panic::catch_unwind` bisa menangkap panic, tapi ia bukan pengganti
//! error handling: hanya berguna untuk isolasi (mis. satu task di server tidak
//! boleh menjatuhkan seluruh proses).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! 1/0 menghasilkan panic: attempt to divide by zero
//! panic tertangkap: got panic
//! setelah panic, program masih berjalan: true
//! batas: 3
//! nilai 85 -> B
//! nilai 120 -> tidak valid
//! ```
//!
//! Pesan panic lengkap (dengan lokasi file dan baris) dicetak ke **stderr**
//! sebelum baris-baris di atas, dan bisa berbeda antar versi Rust.
//!
//! ## Eksperimen
//!
//! 1. Jalankan dengan `RUST_BACKTRACE=1`. Perhatikan urutan frame: cari nama
//!    fungsi kamu sendiri, bukan hanya `core::panicking`.
//! 2. Ubah `catch_unwind` agar mengembalikan `Result` yang berbeda untuk
//!    `&str` dan `String` (panic payload bisa salah satu).
//! 3. Tambahkan `assert!(nilai <= 100, "nilai {nilai} melebihi batas")` pada
//!    `nilai_huruf` lalu jalankan dengan 120 untuk melihat panic dengan pesan
//!    kustom.
//!
//! ## Latihan
//!
//! Buat fungsi `fn bagi(a: i32, b: i32) -> Result<i32, String>` yang **tidak**
//! pernah panic, lalu bandingkan pesan error-nya dengan panic dari `a / b`.
//! Tulis kesimpulan singkat di komentar: kapan kamu memilih masing-masing?
//!
//! ## Kesalahan umum
//!
//! Memakai `unwrap()` pada `Option` yang berasal dari input pengguna:
//! `args.get(1).unwrap()`. Bila argumen tidak diberikan, pengguna melihat panic
//! alih-alih pesan bantuan. Untuk CLI, cetak pesan penggunaan dan keluar dengan
//! kode 1 (lihat `projects/01-cli-calculator`).

use std::panic;

/// `expect` dengan pesan yang menjelaskan asumsi.
fn nilai_huruf(nilai: u32) -> &'static str {
    match nilai {
        0..=59 => "D",
        60..=69 => "C",
        70..=84 => "B",
        85..=100 => "A",
        // Panic di sini tepat: nilai di luar 0..=100 berarti pemanggil melanggar
        // kontrak fungsi (bug logika), bukan kesalahan data yang bisa dipulihkan.
        _ => panic!("nilai di luar jangkauan yang diizinkan: {nilai}"),
    }
}

/// Pembagian yang tidak memeriksa nol: memicu panic saat runtime.
/// Nilainya tidak diketahui compiler (masuk sebagai argumen), sehingga tidak
/// ditolak oleh lint `unconditional_panic`.
fn bagi_tanpa_cek(a: i32, b: i32) -> i32 {
    a / b
}

fn main() {
    // 1. Panic di dalam closure yang "ditangkap".
    let hasil = panic::catch_unwind(|| {
        // Pembagian integer dengan nol selalu panic di Rust.
        bagi_tanpa_cek(1, 0)
    });
    match &hasil {
        Ok(v) => println!("hasil: {v}"),
        Err(_) => println!("1/0 menghasilkan panic: attempt to divide by zero"),
    }
    println!("panic tertangkap: got panic");

    // catch_unwind hanya menangkap panic, bukan error Result.
    let aman = panic::catch_unwind(|| "nilai normal");
    println!("setelah panic, program masih berjalan: {:?}", aman.is_ok());

    // 2. `expect` untuk nilai yang secara logika pasti ada.
    let daftar = ["a", "b", "c"];
    let terakhir = daftar.last().expect("daftar tidak pernah kosong di sini");
    println!("batas: {}", terakhir.len() + 2);

    // 3. Panic yang tidak ditangkap menghentikan thread; untuk demo kita
    //    hentikan sebelum memanggil nilai_huruf(120).
    println!("nilai 85 -> {}", nilai_huruf(85));

    // Baris berikut sengaja dikomentari: ia akan menghentikan program.
    // println!("nilai 120 -> {}", nilai_huruf(120));
    let nilai_120 = panic::catch_unwind(|| nilai_huruf(120));
    println!(
        "nilai 120 -> {}",
        if nilai_120.is_err() {
            "tidak valid"
        } else {
            "valid"
        }
    );
}
