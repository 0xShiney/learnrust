//! # Lesson 15.02 — Macro lanjutan dan kapan menghindarinya
//!
//! **Difficulty:** Lanjutan · **Fase:** 15-advanced-rust
//! **Konsep:** repetisi `$(...)*`, separator, rekursi macro, scope (`#[macro_export]`)
//! **Prasyarat:** `macros1`
//! **Jalankan:** `cargo run --example macros2`
//! **Hasil belajar:** kamu bisa menulis macro dengan jumlah argumen bebas dan
//! memutuskan kapan lebih baik memakai fungsi/generic.
//!
//! ## Penjelasan
//!
//! Repetisi ditulis `$( ... )*` (nol atau lebih), `+` (satu atau lebih), atau
//! dengan separator `$( ... ),*`.
//!
//! ```text
//! macro_rules! jumlahkan {
//!     ($($x:expr),+ $(,)?) => { 0 $( + $x )+ };
//! }
//! ```
//!
//! - `$($x:expr),+` — satu atau lebih ekspresi dipisah koma.
//! - `$(,)?` — koma opsional di akhir (trailing comma).
//! - `0 $( + $x )+` — ekspansi berulang mengikuti pola yang sama.
//!
//! Macro bisa **rekursif**: satu aturan mengonsumsi satu argumen lalu memanggil
//! dirinya sendiri dengan sisanya. Ini cara klasik sebelum ada repetisi.
//!
//! `#[macro_export]` menaruh macro di akar crate agar bisa dipakai crate lain
//! (biasanya `$crate::nama_macro!` di dalamnya).
//!
//! **Kapan tidak memakai macro?** Kalau fungsi atau generic sudah cukup. Macro:
//! lebih sulit di-debug, error-nya membingungkan, tidak muncul di backtrace, dan
//! tidak bisa di-`cargo doc` dengan rapi. Gunakan macro hanya bila kamu butuh
//! jumlah argumen variabel atau bekerja pada sintaks.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! jumlahkan  : 6
//! rata-rata  : 2
//! maksimal   : 9
//! hitung 3   : 3 argumen
//! rekursif   : [1, 2, 3]
//! fungsi     : 7
//! ```
//!
//! ## Eksperimen
//!
//! 1. Panggil `jumlahkan!()` tanpa argumen. Karena pola memakai `+`, hasilnya
//!    error "no rules expected the token `)`". Ubah ke `*` dengan base case `0`.
//! 2. Tambahkan aturan `rata_rata!()` khusus tanpa argumen yang mengembalikan 0.
//! 3. Ubah `hitung!` menjadi fungsi generic `fn hitung<T>(v: &[T]) -> usize` dan
//!    bandingkan keterbacaan pemanggilnya.
//!
//! ## Latihan
//!
//! Buat `macro_rules! json_obj` yang menerima `"kunci": nilai, ...` dan
//! menghasilkan `serde_json::Value` objek. Petunjuk: bangun
//! `serde_json::Map::new()` lalu `insert`.
//!
//! ## Kesalahan umum
//!
//! Lupa `$` pada ekspansi repetisi: menulis `$( + x )+` alih-alih `$( + $x )+`.
//! Error-nya "unknown macro variable" atau "no rules expected token". Aturan
//! mudah: di sisi pola pakai `$x:pola`, di sisi ekspansi pakai `$x`.

/// Repetisi dengan separator koma dan trailing comma opsional.
macro_rules! jumlahkan {
    ($($x:expr),+ $(,)?) => {
        0 $( + $x )+
    };
}

/// Rata-rata dari argumen (dibulatkan ke bawah untuk integer).
macro_rules! rata_rata {
    ($($x:expr),+ $(,)?) => {{
        let nilai = [$($x),+];
        let total: i64 = nilai.iter().map(|v| i64::from(*v)).sum();
        total / nilai.len() as i64
    }};
}

/// Maksimum; memakai iterator agar tidak perlu import di pemanggil.
macro_rules! maksimal {
    ($($x:expr),+ $(,)?) => {{
        let nilai = [$($x),+];
        *nilai.iter().max().expect("minimal satu argumen")
    }};
}

/// Menghitung jumlah argumen.
macro_rules! hitung {
    ($($x:expr),* $(,)?) => {{
        let nilai = [$($x),*];
        nilai.len()
    }};
}

/// Macro rekursif klasik: membangun Vec item per item.
macro_rules! daftar {
    () => { Vec::new() };
    ($kepala:expr $(, $sisa:expr)* $(,)?) => {{
        let mut v = daftar!($($sisa),*);
        v.insert(0, $kepala);
        v
    }};
}

fn main() {
    println!("jumlahkan  : {}", jumlahkan!(1, 2, 3));
    println!("rata-rata  : {}", rata_rata!(1, 2, 3));
    println!("maksimal   : {}", maksimal!(4, 9, 2));
    println!("hitung 3   : {} argumen", hitung!(1, 2, 3));
    println!("rekursif   : {:?}", daftar!(1, 2, 3));

    // Perbandingan: fungsi biasa lebih sederhana untuk kasus tetap.
    println!("fungsi     : {}", jumlah_dua(2, 5));
}

/// Versi fungsi untuk kasus yang tidak butuh variadic.
fn jumlah_dua(a: i32, b: i32) -> i32 {
    a + b
}
