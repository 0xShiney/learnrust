//! # Lesson 15.01 — Declarative macro (`macro_rules!`)
//!
//! **Difficulty:** Lanjutan · **Fase:** 15-advanced-rust
//! **Konsep:** macro_rules, fragment specifier, hygiene, `$crate`
//! **Prasyarat:** fase 06
//! **Jalankan:** `cargo run --example macros1`
//! **Hasil belajar:** kamu bisa menulis macro untuk menghapus boilerplate, dan
//! tahu kapan macro **bukan** jawaban yang tepat.
//!
//! ## Penjelasan
//!
//! Macro bekerja pada **sintaks**, bukan nilai. Ia diekspansi saat compile.
//!
//! ```text
//! macro_rules! nama_macro {
//!     ($pola) => { $ekspansi };
//!     ($a:expr, $b:expr) => { $a + $b };
//! }
//! ```
//!
//! Fragment specifier yang sering dipakai:
//!
//! | Specifier | Cocok untuk |
//! | --- | --- |
//! | `expr` | ekspresi (`1 + 2`, `f()`) |
//! | `ident` | identifier (`nama`) |
//! | `ty` | tipe (`Vec<u8>`) |
//! | `pat` | pola (`Some(x)`) |
//! | `stmt` | statement |
//! | `tt` | satu token tree (paling fleksibel) |
//! | `literal` | literal (`42`, `"teks"`) |
//!
//! **Hygiene**: variabel yang dibuat di dalam macro tidak bocor ke pemanggil dan
//! sebaliknya. Ini mencegah bug nama yang klasik di macro C.
//!
//! Urutan aturan penting: macro mencoba aturan dari atas ke bawah, jadi taruh
//! pola paling spesifik lebih dulu.
//!
//! Macro bukan pengganti fungsi. Gunakan macro hanya bila kamu butuh:
//! - jumlah argumen bervariasi (`println!`, `vec!`),
//! - bekerja pada tipe/sintaks (`assert_eq!` menampilkan ekspresi aslinya),
//! - menghasilkan kode (derive, builder).
//!
//! ## Output yang diharapkan
//!
//! ```text
//! tambah   : 7
//! dua      : 7 7
//! dua      : 3 4
//! nama     : nilai = 42
//! hasil    : 42
//! hitung   : 9
//! tabel    : [("a", 1), ("b", 2)]
//! ```
//!
//! ## Eksperimen
//!
//! 1. Pindahkan aturan `($a:expr, $b:expr)` ke atas aturan `($x:expr)`. Pemanggilan
//!    dua argumen tetap bekerja, tapi panggilan satu argumen bisa salah cocok.
//! 2. Tambahkan aturan yang menerima tiga argumen dan jumlahkan semuanya.
//! 3. Coba `let x = 1; dua!(x);` — perhatikan bahwa `x` di dalam macro adalah
//!    variabel berbeda (hygiene), kecuali diteruskan sebagai argumen.
//!
//! ## Latihan
//!
//! Buat `macro_rules! hashmap` yang menerima pasangan `k => v, ...` dan
//! menghasilkan `HashMap`. Bandingkan dengan `HashMap::from([...])` — mana yang
//! lebih mudah dibaca untuk 10 entri?
//!
//! ## Kesalahan umum
//!
//! Menulis `$x:expr` lalu memakainya dua kali tanpa memperhatikan efek samping:
//! `$x` dievaluasi **dua kali** sehingga `kuadrat!(f())` memanggil `f()` dua kali.
//! Kalau perlu sekali evaluasi, ikat dulu: `{ let v = $x; v * v }`.

/// Macro dengan satu aturan sederhana.
macro_rules! tambah {
    ($a:expr, $b:expr) => {
        $a + $b
    };
}

/// Beberapa aturan: satu argumen vs dua argumen.
macro_rules! dua {
    ($x:expr) => {
        println!("dua      : {} {}", $x, $x)
    };
    ($a:expr, $b:expr) => {
        println!("dua      : {} {}", $a, $b)
    };
}

/// Membuat variabel lokal bernama `nilai` — tidak bocor ke pemanggil (hygiene).
macro_rules! tampilkan {
    ($e:expr) => {{
        let nilai = $e;
        println!("nama     : nilai = {nilai}");
        nilai
    }};
}

/// Evaluasi argumen tepat sekali (menghindari double evaluation).
macro_rules! kuadrat {
    ($x:expr) => {{
        let v = $x;
        v * v
    }};
}

/// Macro yang menghasilkan Vec berisi tuple literal.
macro_rules! tabel {
    ($($k:literal => $v:literal),* $(,)?) => {
        vec![$(($k, $v)),*]
    };
}

fn main() {
    println!("tambah   : {}", tambah!(3, 4));
    dua!(7);
    dua!(3, 4);

    // Hasil macro mengembalikan nilai (blok terakhir), jadi bisa di-assign.
    let nilai = tampilkan!(42);
    println!("hasil    : {nilai}");

    // `kuadrat!` aman meski argumennya ekspresi kompleks.
    println!("hitung   : {}", kuadrat!(1 + 1 + 1));

    // Repetisi: jumlah argumen bebas.
    let data = tabel!["a" => 1, "b" => 2,];
    println!("tabel    : {data:?}");
}
