//! # Lesson 01.07 — Fungsi, return value, expression vs statement
//!
//! **Difficulty:** Pemula · **Fase:** 01-fundamentals
//! **Konsep:** `fn`, parameter bertipe, return type, ekspresi, unit type
//! **Prasyarat:** `strings1`
//! **Jalankan:** `cargo run --example functions1`
//! **Hasil belajar:** kamu bisa memecah program menjadi fungsi dan paham kenapa
//! "baris terakhir tanpa titik koma" adalah nilai kembalian.
//!
//! ## Penjelasan
//!
//! Setiap parameter **wajib** punya anotasi tipe. Return type ditulis setelah
//! `->`. Bila tidak ada nilai yang dikembalikan, return type-nya adalah `()`
//! (unit type) dan boleh dihilangkan.
//!
//! Kunci penting: di Rust, **statement** adalah instruksi yang tidak
//! menghasilkan nilai (`let x = 5;`), sedangkan **expression** menghasilkan
//! nilai (`5 + 3`, `if`, blok `{}`, bahkan `loop`). Isi fungsi adalah deretan
//! statement diakhiri satu expression opsional yang menjadi nilai kembali.
//!
//! Menambahkan titik koma di baris terakhir mengubah ekspresi menjadi statement,
//! sehingga fungsi mengembalikan `()` dan compiler protes dengan
//! `E0308: mismatched types`.
//!
//! Return awal (early return) tetap memakai kata kunci `return`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! luas         : 24
//! keliling     : 20
//! status       : 30 lebih besar
//! bagi(10, 0)  : None
//! statistik    : (3, 15)
//! ---------------
//! ---------------
//! tanpa return : ()
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `return` pada `luas` lalu tulis `lebar * tinggi;` (dengan titik
//!    koma). Error yang muncul: `expected 'i32', found '()'`. Ini cara paling
//!    cepat memahami expression vs statement.
//! 2. Ubah `bagi` agar mengembalikan `Result<i32, String>` dan bandingkan
//!    pemakaiannya dengan `Option`. Fase 05 membahas pola ini secara formal.
//! 3. Tambahkan fungsi dengan parameter `mut` di dalam badan fungsi, misalnya
//!    `fn tambah(mut a: i32) -> i32 { a += 1; a }`. Perhatikan bahwa `mut` pada
//!    parameter hanya berlaku lokal.
//!
//! ## Latihan
//!
//! Tulis `fn diskon(harga: f64, persen: f64) -> f64` yang mengembalikan harga
//! setelah diskon, lalu cetak hasilnya dengan dua desimal. Tangani `persen` di
//! luar 0..=100 dengan mengembalikan harga asli (tanpa panic).
//!
//! ## Kesalahan umum
//!
//! Lupa menulis return type padahal fungsi mengembalikan nilai:
//!
//! ```text
//! fn luas(l: i32, t: i32) { l * t }  // error[E0308]: mismatched types
//! ```
//!
//! Karena return type default `()`, ekspresi `l * t` yang bernilai `i32`
//! dianggap statement yang tidak diinginkan. Perbaikan: `fn luas(l: i32, t: i32) -> i32`.

/// Fungsi dengan dua parameter dan return type eksplisit.
fn luas(lebar: i32, tinggi: i32) -> i32 {
    // Tanpa titik koma: hasil kali ini adalah nilai kembali fungsi.
    lebar * tinggi
}

fn keliling(lebar: i32, tinggi: i32) -> i32 {
    // Ekspresi gabungan tetap satu expression.
    2 * (lebar + tinggi)
}

/// Early return memakai `return` eksplisit.
fn bandingkan(a: i32, b: i32) -> String {
    if b > a {
        return format!("{b} lebih besar");
    }
    format!("{a} lebih besar")
}

/// `Option<i32>` untuk kasus yang mungkin tidak punya nilai.
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

/// Mengembalikan beberapa nilai sekaligus lewat tuple.
fn statistik(data: &[i32]) -> (usize, i32) {
    // `len()` tidak mungkin negatif, jadi usize lebih tepat daripada i32.
    (data.len(), data.iter().sum())
}

/// Fungsi tanpa return type mengembalikan `()`.
fn cetak_garis() {
    println!("---------------");
}

fn main() {
    println!("luas         : {}", luas(4, 6));
    println!("keliling     : {}", keliling(4, 6));
    println!("status       : {}", bandingkan(10, 30));

    // `{nilai:?}` menampilkan Option dalam form Debug: None / Some(x).
    println!("bagi(10, 0)  : {:?}", bagi(10, 0));

    let (jumlah, total) = statistik(&[4, 5, 6]);
    println!("statistik    : ({jumlah}, {total})");

    cetak_garis();
    // Unit value bisa dicetak dengan {:?}.
    println!("tanpa return : {:?}", cetak_garis());
}
