//! # Lesson 06.01 — Generic
//!
//! **Difficulty:** Menengah · **Fase:** 06-traits-generics-and-lifetimes
//! **Konsep:** generic parameter `T`, trait bound, monomorphization, `where`
//! **Prasyarat:** fase 05
//! **Jalankan:** `cargo run --example generics1`
//! **Hasil belajar:** kamu bisa menulis fungsi/struct generic dan menjelaskan
//! kenapa generic Rust tidak menambah biaya runtime.
//!
//! ## Penjelasan
//!
//! Generic memungkinkan satu definisi bekerja untuk banyak tipe, dengan
//! pemeriksaan tipe yang tetap ketat:
//!
//! ```text
//! fn terbesar<T: PartialOrd>(a: T, b: T) -> T { ... }
//! ```
//!
//! `<T: PartialOrd>` berarti "untuk sembarang `T` yang bisa dibandingkan dengan
//! `<`/`>`". Bound inilah yang memberi tahu compiler operasi apa yang legal pada
//! `T`. Tanpa bound, `T` hanya bisa dipindahkan dan di-drop.
//!
//! **Monomorphization**: compiler membuat salinan kode untuk setiap tipe konkret
//! yang dipakai. Karena itu generic **tidak** menambah biaya runtime (tidak ada
//! vtable, tidak ada boxing) — tapi bisa memperbesar binary. Inilah "zero-cost
//! abstraction".
//!
//! Bound bisa ditulis dua cara:
//!
//! ```text
//! fn f<T: Clone + std::fmt::Debug>(x: T) { }
//! fn f<T>(x: T) where T: Clone + std::fmt::Debug { }
//! ```
//!
//! Bentuk `where` lebih terbaca saat bound-nya banyak.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! max int   : 9
//! max float : 2.5
//! max str   : "pear"
//! pasangan  : Pair { kiri: 1, kanan: "satu" }
//! total     : 60
//! dua tipe  : 1, 2, 3 dan x
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus bound `PartialOrd` pada `terbesar`. Error `E0369` menyebut operator
//!    `<` tidak bisa dipakai pada `T` — perhatikan saran compiler menambahkan
//!    bound.
//! 2. Buat `Pair<T>` (bukan `Pair<K, V>`) dan coba isi dengan `i32` dan `&str`.
//!    Error menunjukkan kedua field harus tipe sama.
//! 3. Tambahkan method pada `impl<T: std::fmt::Display> Pair<T> { fn tampil(&self) }`
//!    dan panggil hanya untuk `Pair<i32>`.
//!
//! ## Latihan
//!
//! Tulis `fn ringkasan<T: std::fmt::Display>(data: &[T]) -> String` yang
//! menggabungkan elemen dengan pemisah `", "`. Uji dengan `&[i32]` dan
//! `&[&str]`.
//!
//! ## Kesalahan umum
//!
//! Menambah bound berlebihan (`T: Clone + Debug + PartialEq + ...`) padahal
//! fungsi hanya butuh satu. Setiap bound membatasi pemanggil; tambahkan hanya
//! yang benar-benar dipakai badan fungsi. Compiler akan memberi tahu bila kurang.

/// Generic function dengan bound `PartialOrd` supaya `>` bisa dipakai.
fn terbesar<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

/// Struct generic dengan dua parameter tipe berbeda.
#[derive(Debug)]
struct Pair<K, V> {
    kiri: K,
    kanan: V,
}

/// `impl` dengan bound: method hanya tersedia bila `T: Copy + Add`.
impl<T> Pair<T, T>
where
    T: std::ops::Add<Output = T> + Copy,
{
    fn jumlah(&self) -> T {
        self.kiri + self.kanan
    }
}

/// Generic + bound trait standar: merangkum slice apa pun yang bisa ditampilkan.
fn ringkasan<T: std::fmt::Display>(data: &[T]) -> String {
    data.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn main() {
    println!("max int   : {}", terbesar(3, 9));
    println!("max float : {}", terbesar(2.5, 1.5));
    println!("max str   : {:?}", terbesar("apple", "pear"));

    let p = Pair {
        kiri: 1,
        kanan: "satu",
    };
    println!("pasangan  : {p:?}");

    let angka = Pair {
        kiri: 20,
        kanan: 40,
    };
    println!("total     : {}", angka.jumlah());

    // Satu fungsi, dua tipe konkret: compiler membuat dua versi.
    println!(
        "dua tipe  : {} dan {}",
        ringkasan(&[1, 2, 3]),
        ringkasan(&["x"])
    );
}
