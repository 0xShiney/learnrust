//! # Latihan Advanced — Lifetime, error context, pipeline iterator
//!
//! **Tingkat:** Lanjutan · **Prasyarat:** fase 02 (lifetime), fase 05, fase 06
//! **Jalankan:** `cargo run --example ex_advanced`
//! **Solusi:** `exercises/advanced/solutions/ex_advanced.rs`
//!
//! ## Tugas
//!
//! Parser log sederhana baris-per-baris. Setiap baris berbentuk
//! `LEVEL pesan` (mis. `INFO server siap`).
//!
//! 1. `struct Baris<'a> { level: Level, pesan: &'a str }` — nol alokasi; `pesan`
//!    adalah potongan dari input.
//! 2. `enum Level { Info, Warn, Error }` + `impl FromStr` (error type sendiri).
//! 3. `fn parse<'a>(teks: &'a str) -> impl Iterator<Item = Result<Baris<'a>, Galat>> + 'a`
//!    — lewati baris kosong, hasilkan error untuk level tak dikenal.
//! 4. `ringkas(baris: &[Baris<'_>]) -> HashMap<Level, usize>` dan cetak dalam
//!    urutan level.
//! 5. `fn pertama_error<'a>(teks: &'a str) -> Option<(&'a str, Galat)>` yang
//!    mengembalikan baris bermasalah pertama beserta errornya (latihan lifetime
//!    pada output ganda).
//!
//! Catatan: `Level` perlu `Hash + Eq` (derive) untuk dipakai sebagai key.

use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Level {
    Info,
    Warn,
    Error,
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
        // TODO: cocokkan "INFO"/"WARN"/"ERROR" (case-insensitive).
        Err(Galat {
            baris: s.to_string(),
        })
    }
}

#[derive(Debug)]
struct Baris<'a> {
    level: Level,
    pesan: &'a str,
}

fn parse(teks: &str) -> impl Iterator<Item = Result<Baris<'_>, Galat>> + '_ {
    // TODO: filter baris kosong, split_once(' '), parse level.
    teks.lines().filter(|l| !l.trim().is_empty()).map(|l| {
        Err(Galat {
            baris: l.to_string(),
        })
    })
}

fn ringkas(baris: &[Baris<'_>]) -> HashMap<Level, usize> {
    // TODO
    let _ = baris;
    HashMap::new()
}

fn pertama_error(teks: &str) -> Option<(&str, Galat)> {
    // TODO: kembalikan (baris asli, galat) untuk error pertama.
    let _ = teks;
    None
}

fn main() {
    // Semua varian `Level` dipakai di solusi; di sini hanya ditandai agar
    // struct/enum latihan ini dikompilasi tanpa dead code.
    let _semua_level = [Level::Info, Level::Warn, Level::Error];
    let log = "INFO server siap\nWARN memori 80%\nTRACE tidak dikenal\nERROR gagal konek\n";

    for hasil in parse(log) {
        match hasil {
            Ok(b) => println!("{:?} -> {}", b.level, b.pesan),
            Err(e) => println!("error: {e}"),
        }
    }

    let baik: Vec<Baris<'_>> = parse(log).filter_map(Result::ok).collect();
    println!("ringkasan: {:?}", ringkas(&baik));
    println!("error pertama: {:?}", pertama_error(log));
}
