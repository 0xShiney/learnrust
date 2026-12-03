//! # Lesson 06.02 — Trait
//!
//! **Difficulty:** Menengah · **Fase:** 06-traits-generics-and-lifetimes
//! **Konsep:** mendefinisikan trait, `impl Trait for Type`, kohesi trait
//! **Prasyarat:** `generics1`
//! **Jalankan:** `cargo run --example traits1`
//! **Hasil belajar:** kamu bisa menulis kontrak perilaku dan mengimplementasikannya
//! untuk beberapa tipe, termasuk tipe dari standard library.
//!
//! ## Penjelasan
//!
//! Trait adalah kumpulan method signature yang bisa diimplementasikan banyak
//! tipe. Mirip interface, tapi lebih fleksibel: bisa punya implementasi default,
//! associated type, dan dipakai untuk operator (`Add`, `Index`, `Deref`).
//!
//! ```text
//! trait Bersuara {
//!     fn suara(&self) -> String;
//! }
//! impl Bersuara for Kucing { fn suara(&self) -> String { "meow".into() } }
//! ```
//!
//! Aturan **coherence**: kamu hanya boleh mengimplementasikan trait untuk tipe
//! bila trait **atau** tipe itu berasal dari crate-mu. Karena itu kamu tidak
//! bisa `impl Display for i32` — keduanya milik standard library. Ini mencegah
//! dua crate mendefinisikan implementasi yang bertabrakan.
//!
//! Trait juga bisa dipakai sebagai bound pada generic (`T: Bersuara`) atau
//! sebagai trait object (`&dyn Bersuara`, lesson `trait_objects1`).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! kucing : meow
//! anjing : woof
//! robot  : bip-bop (baterai 90%)
//! semua  : ["meow", "woof", "bip-bop (baterai 90%)"]
//! dua kali: bip-bop (baterai 50%) bip-bop (baterai 50%)
//! ```
//!
//! ## Eksperimen
//!
//! 1. Implementasikan `Bersuara` untuk `String` (tipe std). Ini **gagal** dengan
//!    `E0117: only traits defined in the current crate can be implemented for
//!    arbitrary types` karena trait juga milik crate ini? Coba lalu baca pesannya
//!    — kasus ini legal karena trait milik crate-mu; yang ilegal adalah
//!    `impl Display for String`.
//! 2. Tambahkan method `fn suara_kecil(&self) -> String` pada trait tanpa default,
//!    lalu implementasikan hanya untuk `Kucing`. Compiler menolak implementasi
//!    `Anjing` yang tidak lengkap.
//! 3. Buat trait `Bergerak` dengan method yang mengembalikan `&mut self` dan
//!    rangkai dua pemanggilan.
//!
//! ## Latihan
//!
//! Buat trait `BangunDatar { fn luas(&self) -> f64; fn keliling(&self) -> f64; }`
//! lalu implementasikan untuk `Persegi`, `Lingkaran`, dan `Segitiga`. Hitung
//! total luas dari `Vec<Box<dyn BangunDatar>>`.
//!
//! ## Kesalahan umum
//!
//! Lupa `impl ... for ...` sehingga method trait tidak tersedia. Gejalanya
//! `E0599: no method named 'suara' found`. Periksa tiga hal: apakah trait
//! di-import, apakah `impl` ditulis untuk tipe yang benar, dan apakah signature
//! method sama persis dengan trait (termasuk `&self`).

/// Kontrak perilaku.
trait Bersuara {
    /// Method wajib.
    fn suara(&self) -> String;

    /// Method dengan default: boleh dioverride.
    fn suara_dua_kali(&self) -> String {
        format!("{} {}", self.suara(), self.suara())
    }

    /// Method dengan default yang memakai method lain.
    fn nama(&self) -> &'static str;
}

struct Kucing;
struct Anjing;

struct Robot {
    baterai: u8,
}

impl Bersuara for Kucing {
    fn suara(&self) -> String {
        String::from("meow")
    }

    fn nama(&self) -> &'static str {
        "Kucing"
    }
}

impl Bersuara for Anjing {
    fn suara(&self) -> String {
        String::from("woof")
    }

    fn nama(&self) -> &'static str {
        "Anjing"
    }
}

impl Bersuara for Robot {
    // Meng-override default tidak masalah.
    fn suara(&self) -> String {
        format!("bip-bop (baterai {}%)", self.baterai)
    }

    fn nama(&self) -> &'static str {
        "Robot"
    }
}

/// Fungsi generic yang menerima apa pun yang `Bersuara`.
fn cetak<T: Bersuara>(x: &T) {
    println!("{:<7}: {}", x.nama(), x.suara());
}

fn main() {
    cetak(&Kucing);
    cetak(&Anjing);
    cetak(&Robot { baterai: 90 });

    // Trait object: kumpulan tipe berbeda dalam satu Vec.
    let semua: Vec<Box<dyn Bersuara>> = vec![
        Box::new(Kucing),
        Box::new(Anjing),
        Box::new(Robot { baterai: 90 }),
    ];
    let suara: Vec<String> = semua.iter().map(|x| x.suara()).collect();
    println!("semua  : {suara:?}");

    // Default method bekerja pada semua implementor.
    println!("dua kali: {}", Robot { baterai: 50 }.suara_dua_kali());
}
