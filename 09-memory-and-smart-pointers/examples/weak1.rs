//! # Lesson 09.05 — Reference cycle dan `Weak<T>`
//!
//! **Difficulty:** Lanjutan · **Fase:** 09-memory-and-smart-pointers
//! **Konsep:** kebocoran karena siklus, `Weak`, `upgrade`, relasi parent-child
//! **Prasyarat:** `rc_refcell1`
//! **Jalankan:** `cargo run --example weak1`
//! **Hasil belajar:** kamu bisa mendeteksi dan memutus reference cycle, sehingga
//! memori benar-benar dibebaskan.
//!
//! ## Penjelasan
//!
//! `Rc` membebaskan data saat hitungan mencapai nol. Tetapi bila dua nilai
//! saling memiliki (`parent -> child` dengan `Rc` dan `child -> parent` dengan
//! `Rc`), hitungan keduanya tidak pernah nol. Memori **bocor** — bukan
//! use-after-free, tapi tidak pernah dibebaskan.
//!
//! Solusi: satu arah memakai `Weak<T>`, referensi yang **tidak** menambah
//! hitungan pemilik. `Weak::upgrade()` mengembalikan `Option<Rc<T>>`: `Some` bila
//! data masih hidup, `None` bila sudah di-drop.
//!
//! Konvensi umum: parent memiliki child (`Rc`), child **mengamati** parent
//! (`Weak`).
//!
//! Catatan penting: Rust tidak mendeteksi siklus secara otomatis seperti GC.
//! Ini trade-off yang disengaja — tidak ada collector yang berjalan di runtime.
//! Karena itu, desain graph perlu dipikirkan (arena + index biasanya paling
//! sederhana).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! parent created   : 1 strong
//! child terhubung  : 1 strong (parent), 1 weak (child -> parent)
//! child nama       : daun-1
//! parent tersedia  : true
//! parent di-drop   : 0 strong
//! upgrade sesudah : None
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah field `parent` pada `Child` dari `Weak<Parent>` menjadi
//!    `Rc<Parent>`. Setelah `drop(parent)`, cetak isi field untuk melihat bahwa
//!    data tidak dibebaskan (siklus). Bandingkan dengan versi `Weak`.
//! 2. Panggil `upgrade()` dua kali dan cetak `Rc::strong_count` masing-masing —
//!    setiap `upgrade` sementara menambah hitungan.
//! 3. Buat graph dengan tiga node saling terhubung dan hitung berapa `Weak` yang
//!    kamu butuhkan agar tidak ada siklus.
//!
//! ## Latihan
//!
//! Buat `struct Folder { nama: String, induk: Weak<RefCell<Folder>>, anak: Vec<Rc<...>> }`
//! sederhana (satu level cukup), lalu buktikan folder di-drop setelah semua `Rc`
//! dilepas.
//!
//! ## Kesalahan umum
//!
//! Mengira `Weak` bisa dipakai langsung: `child.parent.nama` tidak bisa karena
//! `Weak` bukan `Rc`. Kamu harus `upgrade()` dulu dan menangani `None`. Itu
//! memang tujuannya: referensi lemah bisa saja sudah tidak valid.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Parent {
    nama: String,
    anak: RefCell<Vec<Rc<Child>>>,
}

#[derive(Debug)]
struct Child {
    nama: String,
    /// `Weak` supaya child tidak menahan parent tetap hidup.
    parent: RefCell<Weak<Parent>>,
}

fn main() {
    let parent = Rc::new(Parent {
        nama: String::from("root"),
        anak: RefCell::new(Vec::new()),
    });
    println!("parent created   : {} strong", Rc::strong_count(&parent));

    let child = Rc::new(Child {
        nama: String::from("daun-1"),
        parent: RefCell::new(Rc::downgrade(&parent)),
    });

    // Parent memiliki child (strong), child hanya mengamati parent (weak).
    parent.anak.borrow_mut().push(Rc::clone(&child));
    println!(
        "child terhubung  : {} strong (parent), {} weak (child -> parent)",
        Rc::strong_count(&parent),
        Rc::weak_count(&parent),
    );
    println!("child nama       : {}", child.nama);

    // Naik dari child ke parent lewat upgrade.
    let naik = child.parent.borrow().upgrade();
    println!("parent tersedia  : {}", naik.is_some());
    drop(naik);

    // Lepaskan semua pemilik parent.
    drop(parent);
    println!("parent di-drop   : 0 strong");

    // `upgrade` setelah data dibebaskan mengembalikan None.
    let sesudah = child.parent.borrow().upgrade();
    println!("upgrade sesudah : {:?}", sesudah.map(|p| p.nama.clone()));
}
