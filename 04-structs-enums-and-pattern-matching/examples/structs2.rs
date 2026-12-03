//! # Lesson 04.02 — `impl`: method dan associated function
//!
//! **Difficulty:** Menengah · **Fase:** 04-structs-enums-and-pattern-matching
//! **Konsep:** `impl`, `&self`, `&mut self`, `self`, associated function
//! **Prasyarat:** `structs1`
//! **Jalankan:** `cargo run --example structs2`
//! **Hasil belajar:** kamu bisa memilih penerima method yang tepat dan tahu
//! kapan memakai `Self` / associated function sebagai constructor.
//!
//! ## Penjelasan
//!
//! Method adalah fungsi yang didefinisikan di dalam blok `impl` dengan parameter
//! pertama berupa bentuk `self`:
//!
//! | Penerima | Arti | Pemakaian |
//! | --- | --- | --- |
//! | `self` | mengambil kepemilikan | mengonsumsi objek (`into_*`) |
//! | `&self` | meminjam, read-only | mayoritas method |
//! | `&mut self` | meminjam, boleh mengubah | `push`, `set_*` |
//!
//! **Associated function** tidak punya `self` dan dipanggil dengan `::`:
//! `String::new()`, `Rekening::baru(...)`. Konvensi penamaan constructor di
//! Rust adalah `new`, `from_*`, `with_*` (bukan nama class seperti di Java).
//!
//! Beberapa blok `impl` boleh ada untuk tipe yang sama — sering dipakai untuk
//! memisahkan `impl` dengan trait bound. Method chaining bekerja karena method
//! mengembalikan `Self` atau `&mut Self`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! rekening   : Rekening { pemilik: "Ana", saldo: 0 }
//! setelah setor 50000: 50000
//! tarik 20000 : Ok(30000)
//! tarik 99000 : Err(SaldoKurang { diminta: 99000, tersedia: 30000 })
//! setelah bonus: 31500
//! ringkasan   : Ana memiliki Rp31500
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `fn tarik(&mut self, ...)` menjadi `fn tarik(&self, ...)` — compiler
//!    menolak `self.saldo -= jumlah` dengan
//!    `cannot assign to data in a '&' reference`.
//! 2. Tambahkan `fn into_pemilik(self) -> String { self.pemilik }` lalu panggil.
//!    Setelah itu coba memakai `rekening` lagi dan lihat `E0382`.
//! 3. Buat dua blok `impl` terpisah untuk `Rekening` (satu untuk saldo, satu
//!    untuk format tampilan). Tetap legal dan sering memperjelas kode.
//!
//! ## Latihan
//!
//! Tambahkan method `fn transfer(&mut self, tujuan: &mut Rekening, jumlah: u64) -> Result<(), Error>`
//! yang menarik dari `self` lalu menyetor ke `tujuan`, dan tidak mengubah apa
//! pun bila saldo tidak cukup.
//!
//! ## Kesalahan umum
//!
//! Memanggil associated function dengan titik: `Rekening.baru("Ana")`. Error
//! `E0599` menyarankan `Rekening::baru(...)`. Ingat aturannya: **`::` untuk
//! yang tidak punya `self`, `.` untuk yang punya `self`**.

/// Error domain untuk penarikan yang gagal.
#[derive(Debug, PartialEq)]
enum ErrorRekening {
    SaldoKurang { diminta: u64, tersedia: u64 },
}

#[derive(Debug)]
struct Rekening {
    pemilik: String,
    saldo: u64,
}

impl Rekening {
    /// Associated function: tidak punya `self`, dipanggil dengan `::`.
    fn baru(pemilik: &str) -> Self {
        Self {
            pemilik: pemilik.to_string(),
            saldo: 0,
        }
    }

    /// `&self`: hanya membaca.
    fn saldo(&self) -> u64 {
        self.saldo
    }

    /// `&mut self`: mengubah state.
    fn setor(&mut self, jumlah: u64) {
        self.saldo += jumlah;
    }

    /// Mengembalikan Result, bukan panic.
    fn tarik(&mut self, jumlah: u64) -> Result<u64, ErrorRekening> {
        if jumlah > self.saldo {
            return Err(ErrorRekening::SaldoKurang {
                diminta: jumlah,
                tersedia: self.saldo,
            });
        }
        self.saldo -= jumlah;
        Ok(self.saldo)
    }

    /// Method chaining: mengembalikan `&mut Self`.
    fn dengan_bonus(&mut self, bonus: u64) -> &mut Self {
        self.saldo += bonus;
        self
    }

    /// `self`: mengonsumsi dan mengembalikan ringkasan teks.
    fn ringkasan(self) -> String {
        format!("{} memiliki Rp{}", self.pemilik, self.saldo)
    }
}

fn main() {
    let mut rekening = Rekening::baru("Ana");
    println!("rekening   : {rekening:?}");

    rekening.setor(50_000);
    println!("setelah setor 50000: {}", rekening.saldo());

    // `Ok`/`Err` dicetak dengan Debug agar mudah dilihat.
    println!("tarik 20000 : {:?}", rekening.tarik(20_000));
    println!("tarik 99000 : {:?}", rekening.tarik(99_000));

    // Method chaining memakai `&mut self` yang dikembalikan tiap langkah.
    rekening.dengan_bonus(1_000).dengan_bonus(500);
    println!("setelah bonus: {}", rekening.saldo());

    // `ringkasan` memakan `rekening`; setelah ini variabel tidak bisa dipakai.
    println!("ringkasan   : {}", rekening.ringkasan());
}
