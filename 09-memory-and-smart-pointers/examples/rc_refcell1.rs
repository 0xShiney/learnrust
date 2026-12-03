//! # Lesson 09.04 — `Rc<RefCell<T>>`
//!
//! **Difficulty:** Lanjutan · **Fase:** 09-memory-and-smart-pointers
//! **Konsep:** kombinasi shared ownership + interior mutability, graph sederhana
//! **Prasyarat:** `refcell1`
//! **Jalankan:** `cargo run --example rc_refcell1`
//! **Hasil belajar:** kamu bisa membuat beberapa pemilik yang semuanya boleh
//! mengubah nilai yang sama, dan tahu kapan pola ini tepat (jarang!) serta kapan
//! itu tanda desain yang perlu diubah.
//!
//! ## Penjelasan
//!
//! `Rc<RefCell<T>>` adalah idiom untuk "shared mutable data" pada satu thread:
//!
//! - `Rc` → banyak pemilik,
//! - `RefCell` → boleh dimutasi lewat `&self`.
//!
//! Pola ini sangat sering muncul pada struktur seperti graph, pohon dengan parent
//! pointer, observer, dan widget tree.
//!
//! **Tapi ingat:** keduanya memindahkan pemeriksaan ke runtime dan menambah
//! biaya. Pada banyak kasus lebih baik:
//!
//! - mengumpulkan data ke satu `Vec`/`HashMap` dan memakai **index** sebagai
//!   "pointer" (pola arena, sangat cepat dan mudah dites),
//! - mengubah desain agar mutasi terjadi di satu tempat (pemilik tunggal).
//!
//! Gunakan `Rc<RefCell<...>>` ketika graph-nya memang dinamis dan kecil.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! node a       : 1
//! setelah set  : 10
//! via pemilik 2: 15
//! jumlah owner : 2
//! pinjaman     : 15
//! reset        : 0
//! ```
//!
//! ## Eksperimen
//!
//! 1. Di luar scope pinjaman, panggil `.borrow_mut()` dua kali sekaligus dan
//!    amati panic runtime.
//! 2. Ganti pola ini dengan arena: `struct Node { nilai: i32 }` + `Vec<Node>` +
//!    index `usize` sebagai referensi. Bandingkan jumlah kode dan kemudahan
//!    debugging.
//! 3. Simpan `Rc<RefCell<Node>>` di dalam `struct` lain dan buat graph dua arah
//!    sederhana; perhatikan bahwa kamu akan butuh `Weak` (lesson berikutnya)
//!    untuk menghindari siklus.
//!
//! ## Latihan
//!
//! Buat `struct Counter(Rc<RefCell<u32>>)` dengan method `tambah(&self)`.
//! Buat tiga `Counter` yang berbagi satu state, tambahkan nilai dari masing-masing,
//! lalu cetak totalnya.
//!
//! ## Kesalahan umum
//!
//! Memakai `Rc<RefCell<T>>` untuk data yang sebenarnya hanya punya satu pemilik.
//! Hasilnya: kode lebih sulit dibaca, tanpa manfaat. Kalau kamu menulis pola ini
//! hanya karena borrow checker menolak `&mut`, langkah pertama adalah
//! mempersempit scope pinjaman (fase 02), bukan langsung lompat ke `RefCell`.

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Node {
    nilai: i32,
}

fn main() {
    // Satu state, dua pemilik.
    let state = Rc::new(RefCell::new(Node { nilai: 1 }));
    let pemilik2 = Rc::clone(&state);

    // Baca lewat pemilik pertama.
    println!("node a       : {}", state.borrow().nilai);

    // Ubah lewat pemilik pertama.
    state.borrow_mut().nilai = 10;
    println!("setelah set  : {}", state.borrow().nilai);

    // Pemilik kedua melihat perubahan yang sama karena menunjuk alokasi yang sama.
    pemilik2.borrow_mut().nilai += 5;
    println!("via pemilik 2: {}", state.borrow().nilai);

    println!("jumlah owner : {}", Rc::strong_count(&state));

    // Pinjaman harus selesai sebelum pemakaian berikutnya.
    {
        let pinjaman = state.borrow();
        println!("pinjaman     : {}", pinjaman.nilai);
    }
    // Sekarang aman untuk borrow_mut lagi.
    state.borrow_mut().nilai = 0;
    println!("reset        : {}", state.borrow().nilai);
}
