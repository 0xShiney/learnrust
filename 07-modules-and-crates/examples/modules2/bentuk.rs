//! Modul `bentuk`: tipe geometri sederhana.
//!
//! File ini adalah isi dari `mod bentuk;` yang dideklarasikan di `main.rs`.
//! Perhatikan: tidak perlu `mod bentuk { ... }` di sini — deklarasi sudah ada di
//! crate root.

/// Persegi dengan sisi `f64`.
#[derive(Debug, Clone, Copy)]
pub struct Persegi {
    sisi: f64, // private: hanya bisa dibuat lewat `baru`
}

impl Persegi {
    pub fn baru(sisi: f64) -> Self {
        Self {
            sisi: sisi.max(0.0),
        }
    }

    pub fn sisi(&self) -> f64 {
        self.sisi
    }

    pub fn luas(&self) -> f64 {
        self.sisi.powi(2)
    }

    pub fn keliling(&self) -> f64 {
        4.0 * self.sisi
    }
}

/// Lingkaran dengan jari-jari `f64`.
#[derive(Debug, Clone, Copy)]
pub struct Lingkaran {
    jari: f64,
}

impl Lingkaran {
    pub fn baru(jari: f64) -> Self {
        Self {
            jari: jari.max(0.0),
        }
    }

    pub fn luas(&self) -> f64 {
        std::f64::consts::PI * self.jari.powi(2)
    }

    pub fn keliling(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.jari
    }
}

/// Helper private: tidak terlihat dari luar modul `bentuk`.
pub(crate) fn skala(nilai: f64) -> f64 {
    nilai.round()
}
