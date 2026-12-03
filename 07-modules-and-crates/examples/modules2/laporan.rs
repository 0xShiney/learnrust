//! Modul `laporan`: memformat hasil.
//!
//! Contoh modul yang memakai modul lain lewat path absolut `crate::`.

use crate::bentuk;

/// Membuat ringkasan dari daftar luas.
pub fn ringkas(luas: &[f64]) -> String {
    let total: f64 = luas.iter().sum();
    format!(
        "laporan     : {} bangun, total luas {:.2}",
        luas.len(),
        total
    )
}

/// Memakai helper `pub(crate)` dari modul lain.
#[allow(dead_code)]
pub fn total_dibulatkan(luas: &[f64]) -> f64 {
    bentuk::skala(luas.iter().sum())
}
