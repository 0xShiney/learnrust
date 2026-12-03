//! # Lesson 09.01 — `Box<T>`
//!
//! **Difficulty:** Menengah · **Fase:** 09-memory-and-smart-pointers
//! **Konsep:** alokasi heap, `Box<T>`, recursive type, `Box<dyn Trait>`
//! **Prasyarat:** fase 06
//! **Jalankan:** `cargo run --example box1`
//! **Hasil belajar:** kamu bisa memakai `Box` ketika ukuran tipe tidak bisa
//! diketahui compile-time atau ketika data terlalu besar untuk dipindah-pindah.
//!
//! ## Penjelasan
//!
//! `Box<T>` menaruh nilai di heap dan menyimpan pointer berukuran tetap di stack.
//! Tiga alasan memakainya:
//!
//! 1. **Tipe rekursif.** Enum `List` di bawah tidak bisa dikompilasi tanpa
//!    indirection, karena ukurannya akan tak terhingga.
//! 2. **Transfer mahal.** Memindahkan `Box` hanya menyalin satu pointer.
//! 3. **Trait object.** `Box<dyn Trait>` menyimpan nilai bertipe dinamis.
//!
//! Seperti pemilik lain, `Box` membebaskan memorinya saat di-drop. Tidak ada
//! `free()` manual.
//!
//! `Deref` membuat `Box<T>` bisa dipakai seperti `&T` (auto-deref), dan `Drop`
//! (implisit) yang membersihkan heap.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! boxed    : 5
//! list     : 3 -> 2 -> 1 -> nil
//! jumlah   : 6
//! ukuran   : Box<i32> = 8 byte, i32 = 4 byte
//! trait    : "meow" dan "woof"
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `Box<>` pada varian `List::Cons` dan jalankan. Error
//!    `E0072: recursive type 'List' has infinite size` beserta saran
//!    `Box<...>` dari compiler.
//! 2. Ubah `let b = Box::new(5);` menjadi array besar `Box::new([0u8; 1024 * 1024])`
//!    lalu pindahkan ke fungsi. Bandingkan ongkos pindahnya (satu pointer) dengan
//!    memindahkan array langsung.
//! 3. Ganti `Box<dyn Hewan>` dengan `Box<Hewan>` (tanpa `dyn`) dan lihat error
//!    saran compiler.
//!
//! ## Latihan
//!
//! Buat `enum Pohon { Daun(i32), Cabang(Box<Pohon>, Box<Pohon>) }` beserta
//! `fn jumlah(&self) -> i32` untuk menjumlahkan semua daun.
//!
//! ## Kesalahan umum
//!
//! Memakai `Box` untuk data kecil yang tidak rekursif:
//! `let x = Box::new(5);` menambah satu alokasi heap tanpa manfaat. Aturan
//! praktis: biarkan tipe "biasa" dulu, dan baru pakai `Box` saat compiler
//! memintanya (tipe rekursif) atau saat profiling menunjukkan pemindahan besar
//! sebagai masalah.

/// Tipe rekursif: tanpa `Box`, ukurannya tak terhingga.
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn jumlah_list(list: &List) -> i32 {
    match list {
        List::Cons(nilai, sisa) => nilai + jumlah_list(sisa),
        List::Nil => 0,
    }
}

/// Menampilkan list sebagai string tanpa rekursi berlebih.
fn tampil_list(list: &List) -> String {
    let mut hasil = Vec::new();
    let mut sekarang = list;
    // `while let` menyatakan "selama masih Cons" lebih ringkas daripada loop+match.
    while let List::Cons(nilai, sisa) = sekarang {
        hasil.push(nilai.to_string());
        sekarang = sisa;
    }
    hasil.push(String::from("nil"));
    hasil.join(" -> ")
}

trait Hewan {
    fn suara(&self) -> &'static str;
}

struct Kucing;
struct Anjing;

impl Hewan for Kucing {
    fn suara(&self) -> &'static str {
        "meow"
    }
}

impl Hewan for Anjing {
    fn suara(&self) -> &'static str {
        "woof"
    }
}

fn main() {
    let boxed = Box::new(5);
    println!("boxed    : {boxed}");

    let list = List::Cons(
        3,
        Box::new(List::Cons(2, Box::new(List::Cons(1, Box::new(List::Nil))))),
    );
    println!("list     : {}", tampil_list(&list));
    println!("jumlah   : {}", jumlah_list(&list));

    println!(
        "ukuran   : Box<i32> = {} byte, i32 = {} byte",
        std::mem::size_of::<Box<i32>>(),
        std::mem::size_of::<i32>()
    );

    // Box<dyn Trait>: nilai bertipe dinamis di heap.
    let hewan: Vec<Box<dyn Hewan>> = vec![Box::new(Kucing), Box::new(Anjing)];
    let suara: Vec<&str> = hewan.iter().map(|h| h.suara()).collect();
    println!("trait    : {:?} dan {:?}", suara[0], suara[1]);
}
