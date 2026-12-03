//! # Lesson 09.02 — `Rc<T>`
//!
//! **Difficulty:** Menengah · **Fase:** 09-memory-and-smart-pointers
//! **Konsep:** reference counting, shared ownership, `Rc::clone`, `strong_count`
//! **Prasyarat:** `box1`
//! **Jalankan:** `cargo run --example rc1`
//! **Hasil belajar:** kamu bisa membagi kepemilikan satu nilai ke beberapa
//! pemilik dan menjelaskan kapan memorinya dibebaskan.
//!
//! ## Penjelasan
//!
//! Terkadang satu data perlu dimiliki beberapa bagian program sekaligus
//! (mis. sebuah node pohon yang dipakai beberapa parent). Ownership tunggal
//! tidak bisa mengekspresikannya tanpa meminjam, dan meminjam menuntut lifetime
//! yang rumit.
//!
//! `Rc<T>` (Reference Counted) menyimpan hitungan pemilik. `Rc::clone(&rc)` —
//! bukan clone data — hanya menambah hitungan dan menyalin pointer. Saat hitungan
//! mencapai nol, data di-drop.
//!
//! Penting:
//!
//! - `Rc` hanya memberi **shared, immutable** akses. Untuk mutasi, kombinasikan
//!   dengan `RefCell` (lesson berikutnya) atau `Cell`.
//! - `Rc` **bukan** `Send`, jadi tidak boleh dikirim ke thread lain. Untuk itu
//!   pakai `Arc` (lesson `mutex_arc1`).
//! - `.clone()` pada `Rc<T>` adalah `Rc::clone(&x)` — murah, bukan deep copy.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! awal         : 1 pemilik, isi "data penting"
//! setelah clone: 2 pemilik
//! a dan b sama?: true
//! setelah drop : 1 pemilik
//! terakhir     : 2 pemilik (data masih hidup)
//! setelah scope: 1 pemilik
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `Rc::clone(&a)` dengan `a.clone()`. Ia **tetap** memanggil
//!    `Rc::clone` (bukan deep copy) — tapi konvensi `Rc::clone(&x)` lebih jelas
//!    bagi pembaca bahwa ini bukan salinan data.
//! 2. Coba `Rc::get_mut(&mut a)` setelah ada dua pemilik. Hasilnya `None`, karena
//!    mutasi tidak aman selama pemilik lain ada.
//! 3. Kirim `Rc` ke `std::thread::spawn` dan baca error `E0277: 'Rc<...>' cannot
//!    be sent between threads safely`.
//!
//! ## Latihan
//!
//! Buat `struct Dokumen { isi: String }` dan bagikan satu `Rc<Dokumen>` ke tiga
//! "viewer" yang masing-masing menyimpan `Rc`-nya. Cetak `Rc::strong_count`
//! sebelum dan sesudah masing-masing viewer di-drop.
//!
//! ## Kesalahan umum
//!
//! Menganggap `Rc` bisa menggantikan `&`. `Rc` membawa biaya: hitungan atomik
//! (pada `Arc`) atau non-atomik (pada `Rc`), dan tidak bisa memberi `&mut`.
//! Kalau satu pemilik sudah cukup, pakai nilai biasa. Kalau pinjaman sudah cukup,
//! pakai `&T`. `Rc` baru masuk ketika **kepemilikan** memang harus dibagi.

use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("data penting"));
    println!(
        "awal         : {} pemilik, isi {:?}",
        Rc::strong_count(&a),
        a.as_str()
    );

    // Rc::clone hanya menambah hitungan; data tidak disalin.
    let b = Rc::clone(&a);
    println!("setelah clone: {} pemilik", Rc::strong_count(&a));

    // Keduanya menunjuk ke alokasi yang sama.
    println!("a dan b sama?: {}", Rc::ptr_eq(&a, &b));

    // Drop satu pemilik -> hitungan turun.
    drop(b);
    println!("setelah drop : {} pemilik", Rc::strong_count(&a));

    // Pemilik terakhir keluar dari scope -> data di-drop tepat di sini.
    {
        let c = Rc::clone(&a);
        println!(
            "terakhir     : {} pemilik (data masih hidup)",
            Rc::strong_count(&c)
        );
    }

    println!("setelah scope: {} pemilik", Rc::strong_count(&a));
}
