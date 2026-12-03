//! DEMONSTRASI ERROR — file ini TIDAK boleh berhasil dikompilasi.
//!
//! Error yang diharapkan: E0499 (cannot borrow as mutable more than once).
//! Lihat `README.md` di direktori ini.
//!
//! Cara mencoba:
//!   rustc --edition 2024 two_mutable_borrows.rs -o /tmp/out

fn main() {
    let mut data = vec![1, 2, 3];

    // Borrow mutable pertama.
    let a = &mut data;

    // ERROR: borrow mutable kedua selama `a` masih dipakai nanti.
    let b = &mut data;

    a.push(4);
    b.push(5);
    println!("{data:?}");
}
