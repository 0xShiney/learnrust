//! # Latihan Beginner 2 — Koleksi dan iterator
//!
//! **Tingkat:** Pemula–Menengah · **Prasyarat:** fase 03
//! **Jalankan:** `cargo run --example ex_collections`
//! **Solusi:** `exercises/beginner/solutions/ex_collections.rs`
//!
//! ## Tugas
//!
//! 1. `statistik(data: &[f64]) -> Option<(f64, f64, f64)>` — (min, max, rata-rata),
//!    `None` bila kosong.
//! 2. `frekuensi(kata: &[&str]) -> Vec<(String, usize)>` terurut dari yang paling
//!    sering muncul; bila sama, urut abjad.
//! 3. `unik(data: &[i32]) -> Vec<i32>` — hapus duplikat **dan** urutkan naik.
//! 4. Cetak hasilnya untuk data uji yang disediakan.

fn statistik(data: &[f64]) -> Option<(f64, f64, f64)> {
    // TODO: gunakan iterator (min_by, max_by, sum) tanpa indexing manual.
    let _ = data;
    None
}

fn frekuensi(kata: &[&str]) -> Vec<(String, usize)> {
    // TODO: HashMap + entry, lalu pindahkan ke Vec dan sortir.
    let _ = kata;
    Vec::new()
}

fn unik(data: &[i32]) -> Vec<i32> {
    // TODO: HashSet lalu koleksi kembali ke Vec dan urutkan.
    let _ = data;
    Vec::new()
}

fn main() {
    println!("statistik  : {:?}", statistik(&[2.0, 4.0, 9.0]));
    println!("frekuensi  : {:?}", frekuensi(&["b", "a", "b"]));
    println!("unik       : {:?}", unik(&[3, 1, 3, 2]));
}
