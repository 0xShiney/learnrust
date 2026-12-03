//! # Lesson 04.03 — Enum
//!
//! **Difficulty:** Menengah · **Fase:** 04-structs-enums-and-pattern-matching
//! **Konsep:** enum dengan data, varian struct-like, `match`, method pada enum
//! **Prasyarat:** `structs2`
//! **Jalankan:** `cargo run --example enums1`
//! **Hasil belajar:** kamu bisa memakai enum untuk menyatakan "salah satu dari
//! beberapa bentuk", dan menangani semuanya dengan `match` yang exhaustive.
//!
//! ## Penjelasan
//!
//! Enum Rust jauh lebih kuat daripada enum di banyak bahasa: setiap varian boleh
//! membawa data sendiri, dengan bentuk berbeda:
//!
//! ```text
//! enum Pesan {
//!     Berhenti,                                   // unit-like
//!     Teks(String),                               // tuple-like
//!     UbahWarna { r: u8, g: u8, b: u8 },           // struct-like
//! }
//! ```
//!
//! Ukuran enum = ukuran varian terbesar + discriminant. Data varian disimpan
//! bersamaan (union), sehingga `Pesan` di atas berukuran sama dengan varian
//! terbesarnya, bukan jumlah semuanya.
//!
//! `match` wajib exhaustive. Ini keuntungan besar: menambah varian baru akan
//! membuat compiler menandai semua `match` yang belum menanganinya, bukan
//! menghasilkan bug diam-diam di runtime.
//!
//! `Option<T>` dan `Result<T, E>` (lesson berikutnya) sebenarnya hanyalah enum
//! biasa dari standard library.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! kirim Berhenti      -> program berhenti
//! kirim Teks          -> teks: "halo"
//! kirim UbahWarna     -> warna #FF0000
//! luas bentuk         -> 12.00
//! keliling            -> 14.00
//! status              -> Ditangguhkan: menunggu verifikasi
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan varian `Gambar { url: String }` pada `Pesan`, lalu jalankan tanpa
//!    mengubah `match`. Error `E0004: non-exhaustive patterns` menunjuk tepat
//!    tempat yang perlu diubah. Itu fitur, bukan gangguan.
//! 2. Hapus satu lengan `match` (mis. `Persegi`) dan lihat error yang sama pada
//!    `luas`.
//! 3. Tambahkan method `fn is_teks(&self) -> bool` memakai `matches!(self, Pesan::Teks(_))`.
//!
//! ## Latihan
//!
//! Buat `enum Perintah { Tambah(i32), Hapus(usize), Tampil, Keluar }` dan sebuah
//! interpreter kecil yang memproses `Vec<Perintah>` sambil menjaga state
//! `Vec<i32>`.
//!
//! ## Kesalahan umum
//!
//! Menambahkan `_ => ...` terlalu dini pada `match` enum milik sendiri. Lengan
//! `_` mematikan pemeriksaan exhaustiveness, sehingga varian baru tidak lagi
//! dilaporkan compiler. Untuk enum internal, tulis semua varian eksplisit.

/// Enum dengan tiga bentuk varian berbeda.
#[derive(Debug)]
enum Pesan {
    Berhenti,
    Teks(String),
    UbahWarna { r: u8, g: u8, b: u8 },
}

/// Enum yang membawa data geometri.
#[derive(Debug, Clone, Copy)]
enum Bentuk {
    Persegi { sisi: f64 },
    PersegiPanjang { lebar: f64, tinggi: f64 },
    Lingkaran { jari: f64 },
}

impl Bentuk {
    /// Method pada enum: `match` terhadap `self`.
    fn luas(&self) -> f64 {
        match self {
            Bentuk::Persegi { sisi } => sisi * sisi,
            Bentuk::PersegiPanjang { lebar, tinggi } => lebar * tinggi,
            Bentuk::Lingkaran { jari } => std::f64::consts::PI * jari * jari,
        }
    }

    fn keliling(&self) -> f64 {
        match *self {
            Bentuk::Persegi { sisi } => 4.0 * sisi,
            Bentuk::PersegiPanjang { lebar, tinggi } => 2.0 * (lebar + tinggi),
            Bentuk::Lingkaran { jari } => 2.0 * std::f64::consts::PI * jari,
        }
    }
}

/// Enum dengan data per varian: "salah satu dari".
#[derive(Debug)]
enum Status {
    Aktif,
    Ditangguhkan { alasan: String },
    Dihapus,
}

impl Status {
    fn tampil(&self) -> String {
        match self {
            // `alasan` di sini adalah `&String` karena `self` dipinjam.
            Status::Ditangguhkan { alasan } => format!("Ditangguhkan: {alasan}"),
            Status::Aktif => String::from("Aktif"),
            Status::Dihapus => String::from("Dihapus"),
        }
    }
}

fn proses(p: Pesan) {
    match p {
        Pesan::Berhenti => println!("kirim Berhenti      -> program berhenti"),
        Pesan::Teks(isi) => println!("kirim Teks          -> teks: {isi:?}"),
        Pesan::UbahWarna { r, g, b } => {
            println!("kirim UbahWarna     -> warna #{r:02X}{g:02X}{b:02X}");
        }
    }
}

fn main() {
    proses(Pesan::Berhenti);
    proses(Pesan::Teks(String::from("halo")));
    proses(Pesan::UbahWarna { r: 255, g: 0, b: 0 });

    // `Persegi { sisi: 3.0 }` -> luas 9, keliling 12.
    // Contoh di bawah memakai persegi panjang agar luas/kelilingnya mirip doc.
    let b = Bentuk::PersegiPanjang {
        lebar: 4.0,
        tinggi: 3.0,
    };
    println!("luas bentuk         -> {:.2}", b.luas());
    println!("keliling            -> {:.2}", b.keliling());

    // Semua varian dibangun agar `match` di atas terbukti lengkap.
    let _varian_bentuk = [
        Bentuk::Persegi { sisi: 3.0 },
        Bentuk::Lingkaran { jari: 1.0 },
    ];
    let _varian_status = [Status::Aktif, Status::Dihapus];

    let status = Status::Ditangguhkan {
        alasan: String::from("menunggu verifikasi"),
    };
    println!("status              -> {}", status.tampil());
}
