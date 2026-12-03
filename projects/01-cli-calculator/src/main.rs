//! Proyek 1 — CLI calculator
//!
//! Kalkulator ekspresi aritmetika dengan prioritas operator, tanda kurung, dan
//! error yang jelas (tanpa panic). Lihat `projects/README.md` untuk spesifikasi
//! lengkap dan langkah pengerjaan.
//!
//! ```bash
//! cargo run --bin cli-calculator -- "2 + 3 * (4 - 1)"
//! cargo run --bin cli-calculator -- "10 / 0"
//! ```

use clap::Parser;
use std::fmt;

#[derive(Parser, Debug)]
#[command(name = "cli-calculator", about = "Kalkulator ekspresi aritmetika")]
struct Args {
    /// Ekspresi yang dihitung, mis. "2 + 3 * (4 - 1)"
    ekspresi: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token {
    Angka(i64),
    Plus,
    Minus,
    Kali,
    Bagi,
    KurungBuka,
    KurungTutup,
}

#[derive(Debug, PartialEq, Eq)]
enum Galat {
    KarakterTakDikenal(char),
    AngkaTidakValid(String),
    KurungTidakSeimbang,
    EkspresiTidakLengkap,
    PembagianNol,
}

impl fmt::Display for Galat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Galat::KarakterTakDikenal(c) => write!(f, "karakter tidak dikenal: {c:?}"),
            Galat::AngkaTidakValid(s) => write!(f, "angka tidak valid: {s:?}"),
            Galat::KurungTidakSeimbang => write!(f, "tanda kurung tidak seimbang"),
            Galat::EkspresiTidakLengkap => write!(f, "ekspresi belum lengkap"),
            Galat::PembagianNol => write!(f, "pembagian dengan nol"),
        }
    }
}

impl std::error::Error for Galat {}

fn tokenize(teks: &str) -> Result<Vec<Token>, Galat> {
    let mut hasil = Vec::new();
    let mut iter = teks.chars().peekable();

    while let Some(&c) = iter.peek() {
        match c {
            ' ' | '\t' | '\n' => {
                iter.next();
            }
            '+' => {
                iter.next();
                hasil.push(Token::Plus);
            }
            '-' => {
                iter.next();
                hasil.push(Token::Minus);
            }
            '*' => {
                iter.next();
                hasil.push(Token::Kali);
            }
            '/' => {
                iter.next();
                hasil.push(Token::Bagi);
            }
            '(' => {
                iter.next();
                hasil.push(Token::KurungBuka);
            }
            ')' => {
                iter.next();
                hasil.push(Token::KurungTutup);
            }
            c if c.is_ascii_digit() => {
                let mut buf = String::new();
                while let Some(&d) = iter.peek() {
                    if d.is_ascii_digit() {
                        buf.push(d);
                        iter.next();
                    } else {
                        break;
                    }
                }
                let n: i64 = buf.parse().map_err(|_| Galat::AngkaTidakValid(buf))?;
                hasil.push(Token::Angka(n));
            }
            lain => return Err(Galat::KarakterTakDikenal(lain)),
        }
    }

    Ok(hasil)
}

/// Parser recursive descent: `ekspresi := suku (('+'|'-') suku)*`.
struct EkspresiParser {
    token: Vec<Token>,
    posisi: usize,
}

impl EkspresiParser {
    fn baru(token: Vec<Token>) -> Self {
        Self { token, posisi: 0 }
    }

    fn lihat(&self) -> Option<Token> {
        self.token.get(self.posisi).copied()
    }

    fn maju(&mut self) -> Option<Token> {
        let t = self.lihat();
        if t.is_some() {
            self.posisi += 1;
        }
        t
    }

    /// suku := faktor (('*'|'/') faktor)*
    fn suku(&mut self) -> Result<i64, Galat> {
        let mut kiri = self.faktor()?;
        while let Some(op) = self.lihat() {
            match op {
                Token::Kali => {
                    self.maju();
                    kiri = kiri.saturating_mul(self.faktor()?);
                }
                Token::Bagi => {
                    self.maju();
                    let kanan = self.faktor()?;
                    if kanan == 0 {
                        return Err(Galat::PembagianNol);
                    }
                    kiri /= kanan;
                }
                _ => break,
            }
        }
        Ok(kiri)
    }

    /// faktor := ANGKA | '(' ekspresi ')' | '-' faktor
    fn faktor(&mut self) -> Result<i64, Galat> {
        match self.maju() {
            Some(Token::Angka(n)) => Ok(n),
            Some(Token::Minus) => Ok(self.faktor()?.saturating_neg()),
            Some(Token::KurungBuka) => {
                let nilai = self.ekspresi()?;
                match self.maju() {
                    Some(Token::KurungTutup) => Ok(nilai),
                    _ => Err(Galat::KurungTidakSeimbang),
                }
            }
            Some(_) => Err(Galat::EkspresiTidakLengkap),
            None => Err(Galat::EkspresiTidakLengkap),
        }
    }

    fn ekspresi(&mut self) -> Result<i64, Galat> {
        let mut kiri = self.suku()?;
        while let Some(op) = self.lihat() {
            match op {
                Token::Plus => {
                    self.maju();
                    kiri = kiri.saturating_add(self.suku()?);
                }
                Token::Minus => {
                    self.maju();
                    kiri = kiri.saturating_sub(self.suku()?);
                }
                _ => break,
            }
        }
        Ok(kiri)
    }
}

fn hitung(ekspresi: &str) -> Result<i64, Galat> {
    let token = tokenize(ekspresi)?;
    if token.is_empty() {
        return Err(Galat::EkspresiTidakLengkap);
    }
    let mut parser = EkspresiParser::baru(token);
    let nilai = parser.ekspresi()?;
    if parser.posisi != parser.token.len() {
        // Sisa token berarti ada kurung tutup berlebih atau dua angka berurutan.
        return Err(Galat::EkspresiTidakLengkap);
    }
    Ok(nilai)
}

fn main() -> std::process::ExitCode {
    let args = Args::parse();
    match hitung(&args.ekspresi) {
        Ok(nilai) => {
            println!("{} = {nilai}", args.ekspresi.trim());
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prioritas_operator() {
        assert_eq!(hitung("2 + 3 * 4").unwrap(), 14);
        assert_eq!(hitung("(2 + 3) * 4").unwrap(), 20);
    }

    #[test]
    fn pembagian_integer() {
        assert_eq!(hitung("7 / 2").unwrap(), 3);
        assert_eq!(hitung("10 / 0"), Err(Galat::PembagianNol));
    }

    #[test]
    fn unary_minus() {
        assert_eq!(hitung("-5 + 2").unwrap(), -3);
        assert_eq!(hitung("3 * -2").unwrap(), -6);
    }

    #[test]
    fn error_jelas() {
        assert_eq!(hitung("1 +"), Err(Galat::EkspresiTidakLengkap));
        assert_eq!(hitung("(1 + 2"), Err(Galat::KurungTidakSeimbang));
        assert!(matches!(
            hitung("1 $ 2"),
            Err(Galat::KarakterTakDikenal('$'))
        ));
    }
}
