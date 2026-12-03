//! # Lesson 09.03 — `RefCell<T>` dan interior mutability
//!
//! **Difficulty:** Menengah–Lanjutan · **Fase:** 09-memory-and-smart-pointers
//! **Konsep:** interior mutability, `borrow`/`borrow_mut`, panic runtime, `Cell`
//! **Prasyarat:** `rc1`
//! **Jalankan:** `cargo run --example refcell1`
//! **Hasil belajar:** kamu bisa mengubah data di balik referensi immutable, dan
//! paham konsekuensinya: aturan borrow dipindah dari compile-time ke runtime.
//!
//! ## Penjelasan
//!
//! Biasanya Rust menolak mutasi lewat `&`. `RefCell<T>` menawarkan jalan keluar
//! yang terkontrol: ia menyimpan nilai **dan** penghitung pinjaman di runtime.
//!
//! | Method | Mengembalikan | Panic bila |
//! | --- | --- | --- |
//! | `borrow()` | `Ref<T>` | ada `borrow_mut()` aktif |
//! | `borrow_mut()` | `RefMut<T>` | ada pinjaman lain aktif |
//! | `try_borrow()` | `Result<Ref<T>, _>` | tidak pernah panic |
//!
//! **Konsekuensi**: pelanggaran aturan borrow menjadi panic saat **runtime**,
//! bukan error kompilasi. Jadi `RefCell` bukan cara "mengakali" borrow checker;
//! ia memindahkan risiko.
//!
//! Kapan berguna? Ketika mutasi perlu terjadi lewat `&self`:
//!
//! - cache internal di dalam method `&self`,
//! - callback yang mengubah state pemanggil,
//! - struktur graph/pohon dengan `Rc<RefCell<Node>>`.
//!
//! `Cell<T>` adalah versi lebih murah untuk tipe `Copy`: `set`/`get` tanpa
//! pinjaman (`Ref`/`RefMut`).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! cache kosong : 0 hit
//! hasil        : 20
//! cache hits   : 1
//! counter      : 3
//! try_borrow   : Err(CellAlreadyBorrowed)
//! ```
//!
//! ## Eksperimen
//!
//! 1. Di dalam blok yang sama, panggil `borrow_mut()` dua kali. Program panic:
//!    `already borrowed: BorrowMutError`. Itu bukti pemeriksaan runtime.
//! 2. Ganti `borrow_mut()` kedua dengan `try_borrow_mut()` dan tangani `Err`.
//!    Tidak ada panic — ini pola yang benar untuk kode produksi.
//! 3. Ganti `Cell<u32>` pada counter menjadi `RefCell<u32>` dan bandingkan
//!    ergonomi (`*c.borrow_mut() += 1` vs `c.set(c.get() + 1)`).
//!
//! ## Latihan
//!
//! Buat `struct Logger { baris: RefCell<Vec<String>> }` dengan method
//! `fn log(&self, pesan: &str)` yang **tidak** memerlukan `&mut self`. Buktikan
//! bahwa beberapa pemegang `&Logger` bisa menulis log bersamaan.
//!
//! ## Kesalahan umum
//!
//! Menyimpan `Ref`/`RefMut` terlalu lama sehingga pinjaman bertumpuk:
//!
//! ```text
//! let r = cell.borrow();
//! let m = cell.borrow_mut();  // panic saat runtime
//! ```
//!
//! Selalu batasi hidup `Ref`/`RefMut` dalam blok kecil, atau pakai `try_*`.
//! Kalau kamu menemukan panic `BorrowMutError` yang jarang, curigai pinjaman
//! yang hidup lebih lama dari yang kamu kira.

use std::cell::{Cell, RefCell};

/// Cache sederhana: mengubah data lewat `&self`.
struct Kalkulator {
    cache: RefCell<Vec<(i32, i32)>>,
    hits: Cell<u32>,
}

impl Kalkulator {
    fn baru() -> Self {
        Self {
            cache: RefCell::new(Vec::new()),
            hits: Cell::new(0),
        }
    }

    /// `&self`, bukan `&mut self`: interior mutability memungkinkan cache diisi.
    fn kuadrat(&self, x: i32) -> i32 {
        // Cari di cache.
        if let Some((_, hasil)) = self.cache.borrow().iter().find(|(n, _)| *n == x) {
            self.hits.set(self.hits.get() + 1);
            return *hasil;
        }

        let hasil = x * x;
        // `borrow_mut()` hidup hanya selama satu statement ini.
        self.cache.borrow_mut().push((x, hasil));
        hasil
    }

    fn hits(&self) -> u32 {
        self.hits.get()
    }
}

fn main() {
    let k = Kalkulator::baru();
    println!("cache kosong : {} hit", k.hits());

    let _ = k.kuadrat(2);
    println!("hasil        : {}", k.kuadrat(2));
    println!("cache hits   : {}", k.hits());

    // Cell<u32>: set/get tanpa pinjaman.
    let counter = Cell::new(0);
    for _ in 0..3 {
        counter.set(counter.get() + 1);
    }
    println!("counter      : {}", counter.get());

    // try_borrow memberi Result, bukan panic.
    let cell = RefCell::new(1);
    let _pegang = cell.borrow_mut();
    let percobaan = cell.try_borrow_mut();
    println!("try_borrow   : {:?}", percobaan.map(|_| ()));
}
