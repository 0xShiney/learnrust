//! # Solusi Advanced — Lifetime, error context, pipeline iterator
//!
//! **Jalankan:** `cargo run --example sol_ex_advanced`

use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    const SEMUA: [Level; 3] = [Level::Info, Level::Warn, Level::Error];

    fn nama(self) -> &'static str {
        match self {
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}

#[derive(Debug)]
struct Galat {
    baris: String,
}

impl std::fmt::Display for Galat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "level tidak dikenal pada baris: {:?}", self.baris)
    }
}

impl std::error::Error for Galat {}

impl FromStr for Level {
    type Err = Galat;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "INFO" => Ok(Level::Info),
            "WARN" => Ok(Level::Warn),
            "ERROR" => Ok(Level::Error),
            _ => Err(Galat {
                baris: s.to_string(),
            }),
        }
    }
}

/// `Baris<'a>` meminjam input; tidak ada alokasi per baris.
#[derive(Debug)]
struct Baris<'a> {
    level: Level,
    pesan: &'a str,
}

fn parse(teks: &str) -> impl Iterator<Item = Result<Baris<'_>, Galat>> + '_ {
    teks.lines().filter(|l| !l.trim().is_empty()).map(|l| {
        // split_once memisahkan pada spasi pertama saja.
        let (level, pesan) = l.split_once(' ').unwrap_or((l, ""));
        let level = Level::from_str(level)?;
        Ok(Baris {
            level,
            pesan: pesan.trim(),
        })
    })
}

fn ringkas(baris: &[Baris<'_>]) -> HashMap<Level, usize> {
    let mut peta = HashMap::new();
    for b in baris {
        *peta.entry(b.level).or_insert(0) += 1;
    }
    peta
}

/// Dua output yang meminjam input: keduanya terikat pada lifetime `'a`.
fn pertama_error(teks: &str) -> Option<(&str, Galat)> {
    teks.lines()
        .filter(|l| !l.trim().is_empty())
        .find_map(|l| parse(l).next().and_then(Result::err).map(|e| (l, e)))
}

fn main() {
    let log = "INFO server siap\nWARN memori 80%\nTRACE tidak dikenal\nERROR gagal konek\n";

    for hasil in parse(log) {
        match hasil {
            Ok(b) => println!("{:<5} -> {}", b.level.nama(), b.pesan),
            Err(e) => println!("error: {e}"),
        }
    }

    let baik: Vec<Baris<'_>> = parse(log).filter_map(Result::ok).collect();
    let r = ringkas(&baik);
    for level in Level::SEMUA {
        println!(
            "{:<5} : {}",
            level.nama(),
            r.get(&level).copied().unwrap_or(0)
        );
    }

    match pertama_error(log) {
        Some((baris, e)) => println!("baris bermasalah {baris:?}: {e}"),
        None => println!("tidak ada error"),
    }
}
