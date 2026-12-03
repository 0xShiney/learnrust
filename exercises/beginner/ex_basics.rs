//! # Latihan Beginner 1 — Variabel, fungsi, kontrol alur
//!
//! **Tingkat:** Pemula · **Prasyarat:** fase 01
//! **Jalankan:** `cargo run --example ex_basics`
//! **Solusi:** `exercises/beginner/solutions/ex_basics.rs` (example `sol_ex_basics`)
//!
//! ## Tugas
//!
//! 1. `celsius_ke_fahrenheit(c: f64) -> f64` — rumus `c * 9.0 / 5.0 + 32.0`.
//! 2. `fizzbuzz(n: u32) -> String` — kelipatan 3 `"Fizz"`, 5 `"Buzz"`, keduanya
//!    `"FizzBuzz"`, selain itu hasil `n.to_string()`.
//! 3. `min_max(data: &[i32]) -> Option<(i32, i32)>` — `None` untuk slice kosong.
//! 4. Cetak tabel FizzBuzz 1..=15 dan hasil konversi 0, 100, -40 °C.
//!
//! Kerjakan satu per satu, jalankan setiap kali selesai. Jangan buka solusi
//! sebelum kamu mencoba sendiri minimal 15 menit.

fn celsius_ke_fahrenheit(c: f64) -> f64 {
    // TODO: implementasikan konversi.
    c
}

fn fizzbuzz(n: u32) -> String {
    // TODO: aturan FizzBuzz. Ingat: kelipatan 15 harus "FizzBuzz", bukan "Fizz".
    n.to_string()
}

fn min_max(data: &[i32]) -> Option<(i32, i32)> {
    // TODO: kembalikan (terkecil, terbesar) atau None bila kosong.
    let _ = data;
    None
}

fn main() {
    println!(
        "celsius_ke_fahrenheit(100.0) = {}",
        celsius_ke_fahrenheit(100.0)
    );
    println!("fizzbuzz(3)  = {}", fizzbuzz(3));
    println!("min_max(&[3,1,2]) = {:?}", min_max(&[3, 1, 2]));

    for n in 1..=15 {
        print!("{} ", fizzbuzz(n));
    }
    println!();
}
