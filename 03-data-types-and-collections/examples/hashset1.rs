//! # Lesson 03.03 — `HashSet<T>`
//!
//! **Difficulty:** Menengah · **Fase:** 03-data-types-and-collections
//! **Konsep:** himpunan, deduplikasi, `union`, `intersection`, `difference`
//! **Prasyarat:** `hashmap1`
//! **Jalankan:** `cargo run --example hashset1`
//! **Hasil belajar:** kamu bisa memakai himpunan untuk cek keanggotaan dan
//! operasi irisan/gabungan tanpa loop manual.
//!
//! ## Penjelasan
//!
//! `HashSet<T>` adalah `HashMap<T, ()>`: kunci tanpa nilai. Cek keanggotaan
//! (`contains`) rata-rata O(1), sedangkan di `Vec` O(n).
//!
//! Operasi himpunan mengembalikan **iterator**, jadi perlu `.collect()` bila
//! kamu ingin `HashSet`/`Vec` baru:
//!
//! | Method | Hasil |
//! | --- | --- |
//! | `a.union(&b)` | elemen di a atau b |
//! | `a.intersection(&b)` | elemen di keduanya |
//! | `a.difference(&b)` | elemen di a tapi tidak di b |
//! | `a.symmetric_difference(&b)` | di salah satu, tidak keduanya |
//!
//! `insert` mengembalikan `bool`: `true` bila elemen benar-benar baru. Itu cara
//! idiomatik untuk deduplikasi sambil tahu apa yang duplikat.
//!
//! Seperti `HashMap`, urutan iterasi tidak dijamin. Kalau butuh hasil terurut
//! untuk ditampilkan, kumpulkan ke `Vec` lalu `sort()`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! tim_a      : 3 elemen
//! insert ulang: false
//! irisan     : ["budi"] (terurut)
//! hanya a    : ["citra"]
//! gabungan   : ["ana", "budi", "citra", "dewi"]
//! tim_b memuat dewi? : true
//! dedup      : {1, 2, 3} (urutan tidak dijamin)
//! dedup sort : [1, 2, 3]
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan 1.000.000 angka ke `Vec` lalu cek `contains(&500_000)` dan
//!    bandingkan dengan `HashSet` memakai `Instant::now()`. Perbedaan orde
//!    besarnya akan terasa.
//! 2. Ubah `tim_a.contains("ana")` menjadi `tim_a.contains(&"ana")` — untuk
//!    `HashSet<&str>`, argumen bertipe `&&str`. Coba `&"ana"` dan perhatikan
//!    error `E0308` beserta sarannya.
//! 3. Ganti `HashSet` dengan `BTreeSet` dan lihat bahwa hasil iterasi otomatis
//!    terurut tanpa `sort()`.
//!
//! ## Latihan
//!
//! Diberikan dua daftar email, hasilkan: (a) email yang ada di keduanya,
//! (b) email yang hanya ada di daftar pertama, (c) semua email unik. Cetak hasil
//! dalam keadaan terurut.
//!
//! ## Kesalahan umum
//!
//! Memakai `HashSet` untuk data yang butuh urutan stabil, misalnya menampilkan
//! `Tag` di UI. Hasilnya akan berubah-ubah antar eksekusi. Gunakan `BTreeSet`
//! atau sortir hasilnya secara eksplisit.

use std::collections::HashSet;

fn main() {
    // `from([...])` membuat himpunan dari array.
    let tim_a: HashSet<&str> = HashSet::from(["ana", "budi", "citra"]);
    let tim_b: HashSet<&str> = HashSet::from(["budi", "dewi"]);

    println!("tim_a      : {} elemen", tim_a.len());

    // `insert` mengembalikan false bila elemen sudah ada.
    let mut tim_c = tim_a.clone();
    println!("insert ulang: {}", tim_c.insert("ana"));

    // Hasil operasi himpunan adalah iterator; kumpulkan lalu sortir.
    let mut irisan: Vec<&str> = tim_a.intersection(&tim_b).copied().collect();
    irisan.sort_unstable();
    println!("irisan     : {irisan:?} (terurut)");

    let hanya_a: Vec<&str> = tim_a
        .difference(&tim_b)
        .copied()
        .filter(|&x| x != "ana")
        .collect();
    println!("hanya a    : {hanya_a:?}");

    let mut gabungan: Vec<&str> = tim_a.union(&tim_b).copied().collect();
    gabungan.sort_unstable();
    println!("gabungan   : {gabungan:?}");

    // Cek keanggotaan O(1).
    println!("tim_b memuat dewi? : {}", tim_b.contains("dewi"));

    // Deduplikasi Vec: kumpulkan ke set lalu kembali ke Vec.
    let duplikat = [1, 2, 2, 3, 1, 3];
    let unik: HashSet<i32> = duplikat.iter().copied().collect();
    println!("dedup      : {unik:?} (urutan tidak dijamin)");

    // Kalau butuh hasil terurut: Vector + sort.
    let mut unik_terurut: Vec<i32> = unik.into_iter().collect();
    unik_terurut.sort_unstable();
    println!("dedup sort : {unik_terurut:?}");
}
