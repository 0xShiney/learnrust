//! # Lesson 03.06 — Sorting dan searching
//!
//! **Difficulty:** Menengah · **Fase:** 03-data-types-and-collections
//! **Konsep:** `sort`, `sort_by_key`, `sort_by`, `binary_search`, `partial_cmp`
//! **Prasyarat:** `iterators2`
//! **Jalankan:** `cargo run --example sorting1`
//! **Hasil belajar:** kamu bisa mengurutkan tipe sederhana maupun struct, dan
//! tahu syarat `binary_search`.
//!
//! ## Penjelasan
//!
//! | Method | Butuh | Catatan |
//! | --- | --- | --- |
//! | `sort()` | `Ord` | stabil, alokasi untuk merge sort |
//! | `sort_unstable()` | `Ord` | lebih cepat, tidak stabil |
//! | `sort_by_key(|x| ...)` | key `Ord` | paling sering dipakai |
//! | `sort_by(|a, b| ...)` | `Ordering` | untuk perbandingan kompleks |
//! | `sort_by_key` + `Reverse` | | urutan menurun |
//!
//! **Stabil** berarti elemen yang dianggap sama tetap pada urutan asalnya. Itu
//! penting ketika mengurutkan dua kali (mis. sort by nama, lalu by nilai).
//!
//! `binary_search` hanya benar jika data **sudah terurut**; ia mengembalikan
//! `Result<usize, usize>`: `Ok(index)` bila ketemu, `Err(index)` adalah posisi
//! sisip yang tepat.
//!
//! `f64` tidak mengimplementasikan `Ord` karena `NaN`. Untuk mengurutkan float,
//! pakai `sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal))` dan
//! pikirkan bagaimana `NaN` diperlakukan.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! asc          : [1, 2, 3, 5, 8]
//! desc         : [8, 5, 3, 2, 1]
//! by len       : ["go", "rust", "python"]
//! struct asc   : [("ana", 27), ("budi", 31)]
//! struct desc  : [("budi", 31), ("ana", 27)]
//! binary ok    : Ok(2)
//! binary miss  : Err(1)
//! float        : [1.5, 2.5, 10.5]
//! dua tingkat  : [("ana", 80), ("budi", 80)]
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `sort_by_key(|(_, umur)| *umur)` dengan `sort()` langsung pada tuple.
//!    Tuple diurutkan leksikografis: nama dulu, baru umur.
//! 2. Hapus `sort()` sebelum `binary_search` dan cari nilai yang tidak ada di
//!    depan. Hasilnya bisa salah tanpa error — bug senyap yang klasik.
//! 3. Tambahkan data dengan nilai sama dan bandingkan `sort` vs `sort_unstable`
//!    untuk melihat perbedaan stabilitas.
//!
//! ## Latihan
//!
//! Buat `struct Produk { nama: String, harga: u32, stok: u32 }` lalu urutkan
//! berdasarkan harga naik; bila harga sama, urutkan berdasarkan nama.
//!
//! ## Kesalahan umum
//!
//! Memanggil `binary_search` pada data yang belum terurut. Tidak ada panic dan
//! tidak ada error compile — hasilnya sekadar salah. Selalu pastikan dengan
//! `sort()` tepat sebelum `binary_search`, atau gunakan `contains`/`iter().any`
//! bila datanya kecil.

use std::cmp::Ordering;

fn main() {
    let mut angka = vec![3, 1, 8, 2, 5];
    angka.sort();
    println!("asc          : {angka:?}");

    // `Reverse` membalik urutan tanpa closure.
    angka.sort_by_key(|&x| std::cmp::Reverse(x));
    println!("desc         : {angka:?}");

    // Mengurutkan berdasarkan panjang string.
    let mut kata = vec!["python", "go", "rust"];
    kata.sort_by_key(|s| s.len());
    println!("by len       : {kata:?}");

    // Struct/tuple: urutkan berdasarkan field tertentu.
    let mut orang = [("budi", 31), ("ana", 27), ("citra", 45)];
    orang.sort_by_key(|(_, umur)| *umur);
    println!("struct asc   : {:?}", &orang[..2]);

    orang.sort_by_key(|(_, umur)| std::cmp::Reverse(*umur));
    println!("struct desc  : {:?}", &orang[..2]);

    // binary_search: data WAJIB terurut.
    let mut cari = [1, 2, 3, 5, 8];
    cari.sort_unstable();
    println!("binary ok    : {:?}", cari.binary_search(&3));
    println!("binary miss  : {:?}", cari.binary_search(&4));

    // Float tidak Ord (karena NaN) -> pakai partial_cmp.
    let mut desimal = vec![10.5, 1.5, 2.5];
    desimal.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    println!("float        : {desimal:?}");

    // Urutan dua tingkat: nilai naik, lalu nama (stabil sort).
    let mut nilai = [("budi", 80), ("ana", 80), ("citra", 90)];
    nilai.sort_by_key(|(_, n)| *n); // stabil: ana sebelum budi dipertahankan
    println!("dua tingkat  : {:?}", &nilai[..2]);
}
