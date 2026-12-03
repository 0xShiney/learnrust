//! # Lesson 15.05 — Unsafe Rust yang terkendali
//!
//! **Difficulty:** Lanjutan · **Fase:** 15-advanced-rust
//! **Konsep:** raw pointer, `unsafe fn`, invariant, `// SAFETY:`, `get_unchecked`
//! **Prasyarat:** seluruh fase 02, 06, 09 (ownership, trait, smart pointer)
//! **Jalankan:** `cargo run --example unsafe1`
//! **Hasil belajar:** kamu bisa menulis blok unsafe yang kecil dan benar, dengan
//! dokumentasi alasan keamanannya — dan tahu kapan **tidak** perlu unsafe.
//!
//! ## Penjelasan
//!
//! `unsafe` membuka lima kemampuan tambahan (dan **hanya** itu):
//!
//! 1. Dereference raw pointer (`*const T`, `*mut T`).
//! 2. Memanggil fungsi/method `unsafe`.
//! 3. Mengakses atau memodifikasi `static mut`.
//! 4. Mengimplementasikan trait `unsafe` (`Send`, `Sync`).
//! 5. Mengakses field `union`.
//!
//! Borrow checker, type checker, dan lifetime tetap berjalan. `unsafe` bukan
//! tombol "matikan compiler".
//!
//! **Kontrak**: setiap blok unsafe memikul **invariant** yang harus kamu jaga.
//! Karena itu budaya Rust mewajibkan komentar:
//!
//! ```text
//! // SAFETY: `ptr` berasal dari `&data` yang hidup selama blok ini, dan
//! // indeks i < data.len() sudah diperiksa di atas.
//! let v = unsafe { *ptr.add(i) };
//! ```
//!
//! Contoh di sini menunjukkan tiga kasus umum: raw pointer di dalam batas,
//! `get_unchecked` setelah bounds check manual, dan `unsafe fn` dengan kontrak
//! terdokumentasi. Perhatikan bahwa versi aman hampir selalu tersedia — dan
//! versi aman yang dipilih di 99% kasus.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! raw pointer  : 60
//! unchecked    : 20
//! via unsafe fn: 7
//! bagi aman    : Some(5)
//! bagi aman (0): None
//! split_at     : ([1, 2], [3, 4])
//! sebagai byte : 1
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus pengecekan `if i < data.len()` sebelum `get_unchecked` dan panggil
//!    dengan indeks 99. Program membaca memori di luar batas — bisa panic, bisa
//!    mencetak sampah. Ini contoh UB yang tidak selalu terlihat.
//! 2. Bungkus `get_unchecked` dengan `debug_assert!(i < len)` dan jalankan dalam
//!    mode debug vs release; amati bedanya.
//! 3. Jalankan `cargo miri run --example unsafe1` (butuh `rustup component add
//!    miri` + nightly) untuk mendeteksi UB secara otomatis.
//!
//! ## Latihan
//!
//! Buat `fn terakhir_unchecked(v: &[i32]) -> i32` **aman** (signature tanpa
//! `unsafe`) yang memakai `get_unchecked` di dalam, dengan komentar `// SAFETY:`
//! dan perilaku yang benar untuk slice kosong (kembalikan 0).
//!
//! ## Kesalahan umum
//!
//! Membuat `unsafe fn` untuk "menghindari repot". API publik sebaiknya **aman**:
//! bungkus unsafe di dalam fungsi biasa dan tangani semua invariant di situ.
//! `unsafe fn` hanya bila pemanggil memang harus memenuhi kontrak yang tidak bisa
//! diperiksa fungsi itu sendiri.

use std::slice;

/// Contoh 1: raw pointer di dalam batas array.
fn jumlah_via_pointer(data: &[i32]) -> i32 {
    let ptr = data.as_ptr();
    let mut total = 0;
    for i in 0..data.len() {
        // SAFETY: `ptr` menunjuk buffer `data` yang hidup selama fungsi ini, dan
        // `i` selalu < data.len() karena loop di atas.
        total += unsafe { *ptr.add(i) };
    }
    total
}

/// Contoh 2: get_unchecked setelah bounds check manual.
fn elemen_kedua(data: &[i32]) -> i32 {
    assert!(data.len() >= 2, "butuh minimal 2 elemen");
    // SAFETY: assert di atas menjamin indeks 1 valid.
    unsafe { *data.get_unchecked(1) }
}

/// Contoh 3: `unsafe fn` dengan kontrak yang harus dipenuhi pemanggil.
///
/// # Safety
///
/// `ptr` harus menunjuk ke memori `i32` yang valid dan bisa dibaca, serta hidup
/// minimal selama pemanggilan ini.
unsafe fn baca_satu(ptr: *const i32) -> i32 {
    // SAFETY: kontrak fungsi menyatakan ptr valid (tanggung jawab pemanggil).
    unsafe { *ptr }
}

/// Pembanding: versi aman yang setara, tanpa unsafe sama sekali.
fn bagi_aman(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

/// Memecah slice memakai fungsi standar (aman) — bandingkan dengan versi manual
/// yang membutuhkan pointer arithmetic.
fn pecah(data: &[i32]) -> (&[i32], &[i32]) {
    data.split_at(data.len() / 2)
}

fn main() {
    let data = [10, 20, 30];
    println!("raw pointer  : {}", jumlah_via_pointer(&data));
    println!("unchecked    : {}", elemen_kedua(&data));

    // Pemanggil `unsafe fn` bertanggung jawab memenuhi kontrak.
    let nilai = 7;
    let ptr = &nilai as *const i32;
    // SAFETY: `ptr` berasal dari referensi lokal `nilai` yang masih hidup.
    println!("via unsafe fn: {}", unsafe { baca_satu(ptr) });

    println!("bagi aman    : {:?}", bagi_aman(10, 2));
    println!("bagi aman (0): {:?}", bagi_aman(10, 0));

    let (kiri, kanan) = pecah(&[1, 2, 3, 4]);
    println!("split_at     : ({kiri:?}, {kanan:?})");

    // Contoh aman lainnya: transmute tidak pernah dipakai di sini — hindari.
    let bytes: &[u8] = b"abc";
    println!("sebagai byte : {}", slice::from_ref(&bytes[0]).len());
}
