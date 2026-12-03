//! # Lesson 03.07 — Studi kasus: word count
//!
//! **Difficulty:** Menengah · **Fase:** 03-data-types-and-collections
//! **Konsep:** gabungan `HashMap`, `Vec`, iterator, slice, sorting
//! **Prasyarat:** `sorting1`
//! **Jalankan:** `cargo run --example wordcount1`
//! **Hasil belajar:** kamu bisa memecah masalah "hitung kata" menjadi langkah
//! kecil, memilih koleksi yang tepat untuk tiap langkah, dan menghasilkan output
//! yang deterministik.
//!
//! ## Penjelasan
//!
//! Program ini melakukan lima hal:
//!
//! 1. Memecah teks menjadi kata (`split_whitespace`) dan membersihkan tanda
//!    baca (`trim_matches`).
//! 2. Menormalkan huruf kecil (`to_lowercase`) supaya "Rust" dan "rust" dihitung
//!    satu.
//! 3. Menghitung frekuensi dengan `HashMap` + `entry`.
//! 4. Mengubah map menjadi `Vec` lalu mengurutkan berdasarkan jumlah (menurun),
//!    dan nama (menaik) bila jumlahnya sama.
//! 5. Menampilkan hasil.
//!
//! Bagian (4) adalah kuncinya: `HashMap` tidak punya urutan, jadi kita pindahkan
//! ke `Vec<(String, usize)>` sebelum sortir. Comparator-nya memakai
//! `b.1.cmp(&a.1)` untuk urutan menurun pada angka, lalu `a.0.cmp(&b.0)` sebagai
//! penentu sekunder.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! Teks: Rust itu cepat. Rust juga aman; aman itu penting.
//! Total kata unik: 7
//! --- peringkat ---
//! 2  aman
//! 2  itu
//! 2  rust
//! 1  cepat
//! 1  juga
//! 1  penting
//! kata terpanjang: Some("penting")
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah comparator menjadi hanya `b.1.cmp(&a.1)`. Kata dengan jumlah sama
//!    akan berubah urutan setiap kali program dijalankan karena urutan asalnya
//!    dari `HashMap`. Itu contoh bug determinisme yang nyata.
//! 2. Tambahkan stopword (`["itu", "juga"]`) dan lewati kata tersebut saat
//!    menghitung. Hasil "total kata unik" akan berubah.
//! 3. Ganti `to_lowercase()` menjadi `to_uppercase()` — perhatikan bahwa kunci
//!    map berubah tetapi jumlahnya tetap.
//!
//! ## Latihan
//!
//! Tambahkan informasi panjang rata-rata kata (dalam karakter) dan cetak tiga
//! kata terpanjang yang muncul lebih dari sekali. Solusi lengkap:
//! `projects/03-word-counter/src/main.rs`.
//!
//! ## Kesalahan umum
//!
//! Menyimpan `&str` (slice) ke dalam `HashMap` padahal sumbernya variabel lokal
//! yang dibuat di dalam fungsi — compiler menolak dengan `E0597`. Gunakan
//! `String` (owned) sebagai kunci bila data berasal dari alokasi lokal.

use std::collections::HashMap;

fn main() {
    let teks = "Rust itu cepat. Rust juga aman; aman itu penting.";
    println!("Teks: {teks}");

    // 1-3: normalisasi + hitung frekuensi.
    let mut frekuensi: HashMap<String, usize> = HashMap::new();
    for mentah in teks.split_whitespace() {
        // Buang tanda baca di awal/akhir kata, lalu kecilkan hurufnya.
        let bersih: String = mentah
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if bersih.is_empty() {
            continue;
        }
        *frekuensi.entry(bersih).or_insert(0) += 1;
    }

    println!("Total kata unik: {}", frekuensi.len());

    // 4: HashMap -> Vec, lalu sortir: jumlah menurun, kemudian kata menaik.
    let mut daftar: Vec<(String, usize)> = frekuensi.into_iter().collect();
    daftar.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    // 5: tampilkan.
    println!("--- peringkat ---");
    for (kata, jumlah) in &daftar {
        println!("{jumlah}  {kata}");
    }

    // Bonus: kata terpanjang.
    let terpanjang = daftar.iter().map(|(k, _)| k).max_by_key(|k| k.len());
    println!("kata terpanjang: {terpanjang:?}");
}
