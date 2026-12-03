//! # Lesson 09.06 — `Deref` dan `Drop`
//!
//! **Difficulty:** Menengah–Lanjutan · **Fase:** 09-memory-and-smart-pointers
//! **Konsep:** deref coercion, `Deref`/`DerefMut`, `Drop`, urutan drop
//! **Prasyarat:** `box1`
//! **Jalankan:** `cargo run --example deref_drop1`
//! **Hasil belajar:** kamu bisa menjelaskan kenapa `&String` bisa dipakai sebagai
//! `&str`, dan kapan destructor berjalan.
//!
//! ## Penjelasan
//!
//! **`Deref`** memungkinkan tipe pembungkus dipakai seperti tipe dalamnya.
//! Inilah mekanisme di balik *deref coercion*:
//!
//! ```text
//! &String  -> &str        (String: Deref<Target = str>)
//! &Vec<T>  -> &[T]        (Vec<T>: Deref<Target = [T]>)
//! &Box<T>  -> &T
//! &Rc<T>   -> &T
//! ```
//!
//! Karena itu fungsi yang menerima `&str` bisa dipanggil dengan `&String` — dan
//! inilah alasan konvensi "parameter `&str`, bukan `&String`".
//!
//! **`Drop`** adalah destructor. Ia berjalan:
//!
//! 1. saat nilai keluar dari scope (urutan **terbalik** dari deklarasi),
//! 2. saat `drop(nilai)` dipanggil eksplisit,
//! 3. saat pemilik terakhir dari `Rc`/`Arc` hilang.
//!
//! Field di-drop dengan urutan deklarasi, setelah `Drop::drop` milik struct
//! sendiri selesai. Kamu tidak bisa memanggil `drop` manual per field; gunakan
//! `Option::take()` atau `std::mem::take` bila perlu mengeluarkan nilai lebih awal.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! deref str    : 5
//! deref slice  : 3
//! deref box    : 42
//! nama         : Budi (4 huruf)
//! counter dibuat: scope-dalam
//! di dalam scope
//! drop counter : selesai (scope-dalam)
//! setelah scope
//! ```
//!
//! Perhatikan bahwa `Drop` berjalan tepat saat scope `_c` berakhir, bukan di
//! akhir `main`.
//!
//! ## Eksperimen
//!
//! 1. Tambahkan `struct Lain;` dengan `impl Drop` dan deklarasikan sebelum
//!    `Counter`. Amati urutan drop terbalik.
//! 2. Panggil `drop(counter)` eksplisit di tengah `main` lalu coba pakai
//!    `counter` setelahnya — error `E0382: use of moved value`.
//! 3. Buat `struct Pembungkus(String)` dengan `impl Deref<Target = String>` dan
//!    panggil `.len()` serta fungsi yang menerima `&str`.
//!
//! ## Latihan
//!
//! Buat `struct Timer` yang mencatat `Instant` saat dibuat, dan pada `Drop`
//! mencetak durasi hidupnya. Buat tiga timer dengan scope berbeda dan amati
//! urutan serta durasinya.
//!
//! ## Kesalahan umum
//!
//! Mengimplementasikan `Deref` untuk mendapatkan "inheritance". `Deref` adalah
//! untuk tipe pintar/wrapper, bukan untuk mewarisi method. Menyalahgunakannya
//! membuat resolusi method membingungkan dan pesan error sulit dibaca. Untuk
//! berbagi perilaku, gunakan trait (fase 06).

use std::ops::Deref;

/// Tipe pembungkus sederhana yang bisa di-deref ke `String`.
struct Nama(String);

impl Deref for Nama {
    type Target = String;

    fn deref(&self) -> &String {
        &self.0
    }
}

struct Counter(&'static str);

impl Counter {
    fn baru(nama: &'static str) -> Self {
        println!("counter dibuat: {nama}");
        Counter(nama)
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        // Destructor: tempat membersihkan resource (file, koneksi, lock).
        println!("drop counter : selesai ({})", self.0);
    }
}

fn hitung_panjang(s: &str) -> usize {
    s.chars().count()
}

fn main() {
    // Deref coercion: &String -> &str.
    let kata = String::from("halo!");
    println!("deref str    : {}", hitung_panjang(&kata));

    // &Vec<i32> -> &[i32].
    let data = vec![1, 2, 3];
    println!("deref slice  : {}", jumlah(&data));

    // &Box<i32> -> &i32.
    let angka = Box::new(42);
    println!("deref box    : {}", *angka);

    // Deref pada tipe buatan sendiri.
    let nama = Nama(String::from("Budi"));
    println!("nama         : {} ({} huruf)", *nama, nama.len());

    {
        let _c = Counter::baru("scope-dalam");
        println!("di dalam scope");
    }
    println!("setelah scope");
}

fn jumlah(data: &[i32]) -> usize {
    data.len()
}
