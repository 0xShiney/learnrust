//! # Lesson 08.02 — Menguji kasus error dan panic
//!
//! **Difficulty:** Menengah · **Fase:** 08-testing-and-debugging
//! **Konsep:** `#[should_panic]`, `matches!`, table-driven test, helper
//! **Prasyarat:** `tests1`
//! **Jalankan:** `cargo test --example tests2`
//! **Hasil belajar:** kamu bisa menguji jalur gagal, bukan hanya jalur sukses —
//! bagian kode yang paling sering berisi bug.
//!
//! ## Penjelasan
//!
//! Untuk menguji `Result`/`Option`, cukup periksa hasilnya:
//!
//! ```text
//! assert!(hasile.is_err());
//! assert!(matches!(hasil, Err(Error::TerlaluBesar { .. })));
//! ```
//!
//! `matches!` memeriksa pola tanpa membongkar, dan lebih terbaca daripada
//! `if let` yang hanya untuk assert.
//!
//! Untuk panic yang memang bagian dari kontrak, pakai `#[should_panic]`:
//!
//! ```text
//! #[test]
//! #[should_panic(expected = "tidak boleh kosong")]
//! fn kosong_panic() { validasi(""); }
//! ```
//!
//! `expected` memeriksa substring pesan panic — jangan persiskan seluruh pesan,
//! karena bisa berubah saat refactor.
//!
//! **Table-driven test**: satu test, banyak kasus, ditulis sebagai array
//! `(input, harapan)`. Jauh lebih ringkas daripada puluhan fungsi test.
//!
//! ## Output yang diharapkan
//!
//! `cargo test --example tests2`:
//!
//! ```text
//! running 5 tests
//! test tests::kosong_panic ... ok
//! test tests::tabel_kasus ... ok
//! test tests::tipe_error_tepat ... ok
//! test tests::validasi_negatif_error ... ok
//! test tests::validasi_ok ... ok
//! ```
//!
//! Urutan baris bisa berbeda karena test berjalan paralel.
//!
//! ## Eksperimen
//!
//! 1. Ubah `expected = "tidak boleh kosong"` menjadi `expected = "pesan lain"`.
//!    Test gagal dengan "panic did not contain expected string".
//! 2. Tambahkan kasus `(i32::MAX, true)` ke tabel dan cek apakah `checked_add`
//!    dipakai — ini menemukan bug overflow yang tidak terlihat di kasus biasa.
//! 3. Ganti satu `assert_eq!(hasil, ...)` menjadi `assert!(hasil.is_err())` dan
//!    pikirkan apa yang hilang: kamu tidak lagi memeriksa **jenis** error.
//!
//! ## Latihan
//!
//! Buat fungsi `fn parse_umur(s: &str) -> Result<u8, UmurError>` dengan tiga
//! varian error (bukan angka, terlalu besar, terlalu muda), lalu tulis test
//! table-driven yang memeriksa varian error yang tepat untuk minimal 5 input.
//!
//! ## Kesalahan umum
//!
//! Test yang selalu lolos karena tidak benar-benar memeriksa apa pun:
//! `let _ = jalankan();` tanpa assert. Aturan: setiap test harus punya minimal
//! satu assertion, dan test harus **pernah gagal** saat kodenya dirusak. Coba
//! rusak kode secara sengaja untuk memastikan test menangkapnya.

/// Error validasi sederhana.
#[derive(Debug, PartialEq)]
enum ErrorValidasi {
    Kosong,
    TerlaluPanjang { max: usize },
}

/// Validasi string dengan dua aturan.
fn validasi(s: &str, max: usize) -> Result<usize, ErrorValidasi> {
    let s = s.trim();
    if s.is_empty() {
        return Err(ErrorValidasi::Kosong);
    }
    if s.chars().count() > max {
        return Err(ErrorValidasi::TerlaluPanjang { max });
    }
    Ok(s.chars().count())
}

/// Panic bila penjumlahan overflow — kontrak yang diuji dengan should_panic.
fn tambah_ketat(a: i32, b: i32) -> i32 {
    a.checked_add(b)
        .expect("overflow: gunakan checked_add di pemanggil")
}

fn main() {
    println!("jalankan `cargo test --example tests2` untuk 5 test");
    println!("validasi(\"abc\", 5) = {:?}", validasi("abc", 5));
    println!("tambah_ketat(1, 2)  = {}", tambah_ketat(1, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validasi_ok() {
        assert_eq!(validasi("  abc  ", 5), Ok(3));
    }

    #[test]
    fn validasi_negatif_error() {
        // Memeriksa jenis error, bukan hanya "ada error".
        assert!(matches!(
            validasi("abcdef", 5),
            Err(ErrorValidasi::TerlaluPanjang { max: 5 })
        ));
    }

    #[test]
    fn tipe_error_tepat() {
        assert_eq!(validasi("   ", 5), Err(ErrorValidasi::Kosong));
    }

    #[test]
    #[should_panic(expected = "overflow")]
    fn kosong_panic() {
        tambah_ketat(i32::MAX, 1);
    }

    #[test]
    fn tabel_kasus() {
        // Table-driven: satu test, banyak kasus.
        let kasus = [
            ("abc", 5, true),
            ("abcdef", 5, false),
            ("", 5, false),
            ("     ", 5, false),
        ];
        for (input, max, harapan_ok) in kasus {
            let hasil = validasi(input, max);
            assert_eq!(
                hasil.is_ok(),
                harapan_ok,
                "input {input:?} dengan max {max} menghasilkan {hasil:?}"
            );
        }
    }
}
