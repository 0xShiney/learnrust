//! Operasi matematika kecil dengan error type kustom.
//!
//! Modul ini menjadi contoh nyata untuk lesson error handling:
//! `Result` + `enum` error + implementasi `std::error::Error` (lewat `thiserror`).
//!
//! ```
//! use rust_learning_lab::math::safe_div;
//!
//! assert_eq!(safe_div(10, 2).unwrap(), 5);
//! assert!(safe_div(1, 0).is_err());
//! ```

use std::fmt;
use std::num::ParseIntError;

/// Error yang mungkin terjadi pada operasi di modul ini.
///
/// `thiserror` hanya menghapus boilerplate `impl Display` dan `impl Error`;
/// konsepnya tetap `enum` biasa yang bisa di-`match`.
#[derive(Debug, thiserror::Error)]
pub enum MathError {
    #[error("pembagian dengan nol tidak terdefinisi")]
    DivisionByZero,

    #[error("input `{input}` bukan angka valid: {source}")]
    InvalidNumber {
        input: String,
        #[source]
        source: ParseIntError,
    },

    #[error("hasil di luar jangkauan i64")]
    Overflow,
}

/// Membagi `a` dengan `b`, mengembalikan error alih-alih panic.
pub fn safe_div(a: i64, b: i64) -> Result<i64, MathError> {
    if b == 0 {
        return Err(MathError::DivisionByZero);
    }
    a.checked_div(b).ok_or(MathError::Overflow)
}

/// Mengubah teks menjadi bilangan, dengan pesan error yang menyimpan input asli.
pub fn parse_number(input: &str) -> Result<i64, MathError> {
    input
        .trim()
        .parse::<i64>()
        .map_err(|source| MathError::InvalidNumber {
            input: input.to_string(),
            source,
        })
}

/// Greatest common divisor dengan algoritma Euclid (iteratif, tanpa rekursi).
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

/// Contoh manual `impl Display` — bandingkan dengan `#[derive]` di atas.
pub struct Temperature(pub f64);

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pembagian_normal() {
        assert_eq!(safe_div(9, 3).unwrap(), 3);
    }

    #[test]
    fn pembagian_dengan_nol_error() {
        assert!(matches!(safe_div(1, 0), Err(MathError::DivisionByZero)));
    }

    #[test]
    fn parse_gagal_menyimpan_input() {
        let err = parse_number("abc").unwrap_err();
        assert!(err.to_string().contains("abc"));
    }

    #[test]
    fn gcd_bekerja() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(0, 7), 7);
    }
}
