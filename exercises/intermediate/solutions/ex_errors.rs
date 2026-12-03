//! # Solusi Intermediate 3 — Error handling
//!
//! **Jalankan:** `cargo run --example sol_ex_errors`

#[derive(Debug)]
struct Pendaftaran {
    nama: String,
    umur: String,
    email: String,
}

#[derive(Debug)]
struct PendaftaranValid {
    nama: String,
    umur: u8,
    email: String,
}

#[derive(Debug)]
enum GalatDaftar {
    NamaKosong,
    UmurBukanAngka(String),
    UmurDiLuarBatas(u8),
    EmailTidakValid(String),
}

impl std::fmt::Display for GalatDaftar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GalatDaftar::NamaKosong => write!(f, "nama tidak boleh kosong"),
            GalatDaftar::UmurBukanAngka(v) => write!(f, "umur {v:?} bukan angka"),
            GalatDaftar::UmurDiLuarBatas(v) => write!(f, "umur {v} di luar 13..=120"),
            GalatDaftar::EmailTidakValid(v) => write!(f, "email {v:?} tidak valid"),
        }
    }
}

impl std::error::Error for GalatDaftar {}

/// Validasi email sederhana: satu `@`, ada teks di kedua sisi, dan titik setelah
/// `@`. Validasi email lengkap butuh RFC 5322 — terlalu rumit untuk form biasa.
fn valid_email(email: &str) -> bool {
    let mut bagian = email.split('@');
    let (Some(lokal), Some(domain), None) = (bagian.next(), bagian.next(), bagian.next()) else {
        return false;
    };
    !lokal.is_empty() && !domain.is_empty() && domain.contains('.') && !domain.starts_with('.')
}

fn validasi(p: &Pendaftaran) -> Result<PendaftaranValid, GalatDaftar> {
    let nama = p.nama.trim();
    if nama.is_empty() {
        return Err(GalatDaftar::NamaKosong);
    }

    let umur: u8 = p
        .umur
        .trim()
        .parse()
        .map_err(|_| GalatDaftar::UmurBukanAngka(p.umur.clone()))?;

    if !(13..=120).contains(&umur) {
        return Err(GalatDaftar::UmurDiLuarBatas(umur));
    }

    if !valid_email(p.email.trim()) {
        return Err(GalatDaftar::EmailTidakValid(p.email.clone()));
    }

    Ok(PendaftaranValid {
        nama: nama.to_string(),
        umur,
        email: p.email.trim().to_lowercase(),
    })
}

fn parse_banyak(daftar: &[Pendaftaran]) -> (Vec<PendaftaranValid>, Vec<GalatDaftar>) {
    let mut ok = Vec::new();
    let mut gagal = Vec::new();
    for p in daftar {
        match validasi(p) {
            Ok(v) => ok.push(v),
            Err(e) => gagal.push(e),
        }
    }
    (ok, gagal)
}

fn main() {
    let daftar = vec![
        Pendaftaran {
            nama: String::from("ani"),
            umur: String::from("20"),
            email: String::from("Ani@Contoh.id"),
        },
        Pendaftaran {
            nama: String::from("  "),
            umur: String::from("20"),
            email: String::from("x@y.id"),
        },
        Pendaftaran {
            nama: String::from("budi"),
            umur: String::from("dua puluh"),
            email: String::from("budi@contoh.id"),
        },
        Pendaftaran {
            nama: String::from("citra"),
            umur: String::from("200"),
            email: String::from("citra@contoh.id"),
        },
    ];

    let (ok, gagal) = parse_banyak(&daftar);
    println!("valid: {}", ok.len());
    for v in &ok {
        println!("  {} ({}) <{}>", v.nama, v.umur, v.email);
    }
    for g in &gagal {
        println!("gagal: {g}");
    }
}
