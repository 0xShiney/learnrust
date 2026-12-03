//! # Latihan Intermediate 1 — Ownership, borrow, slice
//!
//! **Tingkat:** Menengah · **Prasyarat:** fase 02
//! **Jalankan:** `cargo run --example ex_ownership`
//! **Solusi:** `exercises/intermediate/solutions/ex_ownership.rs`
//!
//! ## Tugas
//!
//! 1. `ambil_terakhir(v: &mut Vec<String>) -> Option<String>` — ambil pemilik
//!    elemen terakhir (bukan clone).
//! 2. `tanpa_spasi(teks: &str) -> &str` — kembalikan potongan setelah spasi
//!    pertama; bila tidak ada spasi, seluruh input. Perhatikan lifetime.
//! 3. `kata_terpanjang(teks: &str) -> Option<&str>` — kata terpanjang (dipisah
//!    spasi). Bila seri, kata yang muncul lebih dulu.
//! 4. `jumlah_kata(teks: &str) -> usize` tanpa mengalokasi String baru.

fn ambil_terakhir(v: &mut Vec<String>) -> Option<String> {
    // TODO: pikirkan cara mengambil tanpa clone dan tanpa menyalin seluruh Vec.
    let _ = v;
    None
}

fn tanpa_spasi(teks: &str) -> &str {
    // TODO: pakai split_once atau find. Return type harus terhubung ke `teks`.
    teks
}

fn kata_terpanjang(teks: &str) -> Option<&str> {
    // TODO: max_by_key pada split_whitespace.
    let _ = teks;
    None
}

fn jumlah_kata(teks: &str) -> usize {
    // TODO: split_whitespace().count() — nol alokasi.
    let _ = teks;
    0
}

fn main() {
    let mut v = vec![String::from("a"), String::from("b")];
    println!("terakhir   : {:?}", ambil_terakhir(&mut v));
    println!("tanpa_spasi: {:?}", tanpa_spasi("halo dunia"));
    println!("terpanjang : {:?}", kata_terpanjang("aku belajar rust"));
    println!("jumlah     : {}", jumlah_kata("aku belajar rust"));
}
