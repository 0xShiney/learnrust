//! # Lesson 02.10 — Lifetime di dalam struct
//!
//! **Difficulty:** Lanjutan · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** `struct` dengan referensi, `impl` ber-lifetime, kapan memilih owned
//! **Prasyarat:** `lifetimes1`
//! **Jalankan:** `cargo run --example lifetimes2`
//! **Hasil belajar:** kamu bisa membuat struct yang meminjam data (tanpa
//! alokasi), dan tahu kapan sebaiknya memakai `String` milik sendiri.
//!
//! ## Penjelasan
//!
//! Struct boleh menyimpan referensi, tetapi setiap referensi butuh lifetime
//! yang dideklarasikan:
//!
//! ```text
//! struct Kutipan<'a> {
//!     teks: &'a str,
//! }
//! ```
//!
//! Artinya: "sebuah `Kutipan` tidak boleh hidup lebih lama daripada data yang
//! dipinjamnya". Compiler memastikan ini di setiap tempat `Kutipan` dipakai.
//!
//! Lifetime pada struct menular ke `impl`:
//!
//! ```text
//! impl<'a> Kutipan<'a> { fn isi(&self) -> &'a str { self.teks } }
//! ```
//!
//! Kapan memakai referensi di struct? Ketika struct itu **sementara**: hasil
//! parsing, view, iterator, atau pembungkus yang tidak keluar dari fungsi.
//!
//! Kapan **tidak**? Ketika struct disimpan di koleksi jangka panjang, dikirim
//! ke thread, atau dikembalikan dari fungsi yang datanya lokal. Dalam kasus itu
//! pakai `String`/`Vec` (owned) — lebih sederhana dan sering lebih cepat secara
//! keseluruhan, karena tidak memaksa pemanggil menyimpan sumber data.
//!
//! Aturan praktis: mulai dari owned; ubah ke referensi hanya jika profiling
//! menunjukkan alokasi sebagai masalah.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! kutipan   : "Rust aman" (dari bab 1)
//! kata      : 2
//! owned     : "Rust aman" (bisa disimpan lama)
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan `let rusak; { let s = String::from("sementara"); rusak = Kutipan { teks: &s }; }`
//!    lalu cetak `rusak.teks`. Error `E0597: 's' does not live long enough`.
//!    Ini perlindungan inti dari lifetime.
//! 2. Ubah field `teks` menjadi `String` dan hapus semua lifetime. Perhatikan
//!    bahwa struct menjadi lebih mudah dipakai (bisa dikembalikan dari fungsi),
//!    dengan biaya satu alokasi.
//! 3. Tambahkan method `fn potong(&self, n: usize) -> &'a str` dan panggil
//!    dengan `n` melebihi panjang. Gunakan `.get(..n).unwrap_or(self.teks)`.
//!
//! ## Latihan
//!
//! Buat `struct Baris<'a> { nomor: usize, isi: &'a str }` beserta method
//! `fn kata(&self) -> usize`, lalu hasilkan `Vec<Baris>` dari sebuah teks
//! multi-baris. Solusi: `exercises/advanced/solutions/ex_lifetime1.rs`.
//!
//! ## Kesalahan umum
//!
//! Menyimpan `&str` di struct yang dikembalikan dari fungsi dengan data lokal:
//!
//! ```text
//! fn buat() -> Kutipan<'static> {          // salah
//!     let s = String::from("x");
//!     Kutipan { teks: &s }                 // E0597
//! }
//! ```
//!
//! Menulis `'static` tidak memperbaiki apa pun — ia hanya membuat batasannya
//! lebih ketat. Solusinya: struct memiliki datanya (`String`), atau fungsi
//! menerima `&'a str` dari pemanggil dan mengembalikan `Kutipan<'a>`.

/// Struct yang meminjam teks. Tidak ada alokasi saat membuatnya.
#[derive(Debug)]
struct Kutipan<'a> {
    teks: &'a str,
    sumber: &'a str,
}

// `impl<'a>` menghubungkan lifetime struct ke method-methodnya.
impl<'a> Kutipan<'a> {
    /// Constructor: semua input harus hidup minimal selama `'a`.
    fn baru(teks: &'a str, sumber: &'a str) -> Self {
        Self { teks, sumber }
    }

    /// Mengembalikan referensi dengan lifetime `'a` (bukan `&self`), sehingga
    /// hasilnya tetap valid meski `&self` sudah tidak dipakai.
    fn isi(&self) -> &'a str {
        self.teks
    }

    fn jumlah_kata(&self) -> usize {
        self.teks.split_whitespace().count()
    }
}

/// Versi owned: tidak butuh lifetime, lebih mudah dipakai jangka panjang.
#[derive(Debug)]
struct KutipanOwned {
    teks: String,
}

impl KutipanOwned {
    fn baru(teks: &str) -> Self {
        Self {
            teks: teks.to_string(),
        }
    }
}

fn main() {
    // Data sumber hidup lebih lama daripada struct.
    let isi_bab = String::from("Rust aman");
    let judul = "bab 1";

    let k = Kutipan::baru(&isi_bab, judul);
    println!("kutipan   : {:?} (dari {})", k.isi(), k.sumber);
    println!("kata      : {}", k.jumlah_kata());

    // Versi owned bisa hidup mandiri, bahkan setelah `isi_bab` hilang.
    let owned = KutipanOwned::baru(&isi_bab);
    drop(isi_bab); // membebaskan sumber; `owned` tetap valid
    println!("owned     : {:?} (bisa disimpan lama)", owned.teks);
}
