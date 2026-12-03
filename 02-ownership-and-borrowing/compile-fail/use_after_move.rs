//! DEMONSTRASI ERROR — file ini TIDAK boleh berhasil dikompilasi.
//!
//! Error yang diharapkan: E0382 (borrow of moved value).
//! Lihat `README.md` di direktori ini untuk penjelasan dan perbaikannya.
//!
//! Cara mencoba:
//!   rustc --edition 2024 use_after_move.rs -o /tmp/out

fn main() {
    let s = String::from("halo");

    // Kepemilikan buffer heap berpindah dari `s` ke `t`.
    let t = s;

    // ERROR: `s` sudah tidak memiliki nilai apa pun.
    println!("s = {s}");

    // Baris ini valid; hanya `t` yang menjadi pemilik.
    println!("t = {t}");
}
