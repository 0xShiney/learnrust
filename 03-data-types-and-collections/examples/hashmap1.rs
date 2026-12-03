//! # Lesson 03.02 — `HashMap<K, V>`
//!
//! **Difficulty:** Menengah · **Fase:** 03-data-types-and-collections
//! **Konsep:** map key-value, `entry` API, iterasi tidak berurutan
//! **Prasyarat:** `vec1`
//! **Jalankan:** `cargo run --example hashmap1`
//! **Hasil belajar:** kamu bisa menghitung/mengelompokkan data dengan `entry`,
//! dan tahu kenapa urutan iterasi `HashMap` tidak bisa diandalkan.
//!
//! ## Penjelasan
//!
//! `HashMap<K, V>` menyimpan pasangan key-value dengan lookup rata-rata O(1).
//! Key harus mengimplementasikan `Hash + Eq` (tipe umum sudah).
//!
//! Pola paling penting adalah **entry API**, yang menghindari dua kali lookup:
//!
//! ```text
//! *peta.entry(key).or_insert(0) += 1;          // hitung kemunculan
//! peta.entry(key).or_insert_with(Vec::new);    // buat nilai mahal bila perlu
//! peta.entry(key).and_modify(|v| *v += 1).or_insert(1);
//! ```
//!
//! **Urutan iterasi tidak dijamin** dan bisa berbeda tiap kali program berjalan
//! (hash seed acak untuk mencegah HashDoS). Kalau butuh urutan deterministik,
//! pakai `BTreeMap` (terurut berdasarkan key) atau kumpulkan key ke `Vec` lalu
//! sortir.
//!
//! `HashMap::get` mengembalikan `Option<&V>`; untuk mendapat salinan nilai
//! `Copy` pakai `.copied()`, atau `.cloned()` untuk `Clone`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! skor ana   : Some(90)
//! skor budi  : None
//! jumlah kata: {"rust": 2, "itu": 2, "cepat": 1, "aman": 1}
//! urut       : [("aman", 1), ("cepat", 1), ("itu", 2), ("rust", 2)]
//! total nilai: 4
//! hapus budi : Some(70), sekarang 3 entri
//! ```
//!
//! Urutan baris `jumlah kata` **bisa berbeda** di setiap eksekusi. Baris `urut`
//! selalu sama karena kita mengurutkannya sendiri.
//!
//! ## Eksperimen
//!
//! 1. Ganti `HashMap` dengan `BTreeMap` pada bagian `urut` dan bandingkan
//!    hasilnya — `BTreeMap` otomatis terurut tapi insert lebih lambat.
//! 2. Hapus `.copied()` pada `get` lalu coba `+= 1`. Error `E0368`: tidak bisa
//!    menambahkan ke `&i32` tanpa deref.
//! 3. Tambahkan `peta.insert("kunci", 1);` dua kali dengan nilai berbeda dan
//!    amati bahwa `insert` **menimpa** nilai lama dan mengembalikan nilai lama
//!    sebagai `Option<V>`.
//!
//! ## Latihan
//!
//! Buat `fn grup_kata(kalimat: &str) -> HashMap<char, Vec<String>>` yang
//! mengelompokkan kata berdasarkan huruf pertamanya. Solusi:
//! `exercises/intermediate/solutions/ex_collections2.rs`.
//!
//! ## Kesalahan umum
//!
//! Meng-iterasi `HashMap` dan menganggap urutannya selalu sama seperti saat
//! insert. Kode yang bergantung pada urutan akan lulus di laptopmu lalu gagal di
//! server. Untuk output stabil, sortir dulu:

use std::collections::BTreeMap;
use std::collections::HashMap;

fn main() {
    let mut skor: HashMap<&str, i32> = HashMap::new();
    skor.insert("ana", 90);
    skor.insert("citra", 85);

    // `get` mengembalikan Option<&i32>; `copied()` mengubahnya jadi Option<i32>.
    println!("skor ana   : {:?}", skor.get("ana").copied());
    println!("skor budi  : {:?}", skor.get("budi").copied());

    // --- Menghitung frekuensi kata dengan entry API ---
    let kalimat = "rust itu cepat rust itu aman";
    let mut frekuensi: HashMap<String, usize> = HashMap::new();
    for kata in kalimat.split_whitespace() {
        // `entry` mencari sekali, lalu `or_insert` menyisipkan 0 bila belum ada.
        *frekuensi.entry(kata.to_string()).or_insert(0) += 1;
    }
    println!("jumlah kata: {frekuensi:?}");

    // --- Urutan deterministik: pindahkan ke BTreeMap lalu sortir per nilai ---
    let terurut: BTreeMap<&String, &usize> = frekuensi.iter().collect();
    let sebagai_vec: Vec<(&str, usize)> = terurut.iter().map(|(k, v)| (k.as_str(), **v)).collect();
    println!("urut       : {sebagai_vec:?}");

    // --- Menjumlahkan semua nilai ---
    let total: usize = frekuensi.values().sum();
    println!("total nilai: {total}");

    // --- Menghapus key ---
    skor.insert("budi", 70);
    let lama = skor.remove("budi");
    println!("hapus budi : {lama:?}, sekarang {} entri", skor.len());
}
