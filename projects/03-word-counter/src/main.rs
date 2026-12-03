//! Proyek 3 — Word counter
//!
//! Menghitung frekuensi kata dari berkas atau stdin. Lihat `projects/README.md`.
//!
//! ```bash
//! echo "halo dunia halo" | cargo run -q --bin word-counter
//! cargo run -q --bin word-counter -- README.md --teratas 5
//! ```

use clap::Parser;
use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "word-counter", about = "Hitung frekuensi kata")]
struct Args {
    /// Berkas yang dihitung; tanpa argumen membaca stdin
    berkas: Option<PathBuf>,
    /// Jumlah kata teratas yang ditampilkan
    #[arg(short, long, default_value_t = 10)]
    teratas: usize,
    /// Buang kata umum (stopword) bahasa Indonesia/Inggris
    #[arg(long)]
    tanpa_stopword: bool,
}

const STOPWORD: [&str; 20] = [
    "dan", "atau", "yang", "di", "ke", "dari", "untuk", "dengan", "ini", "itu", "adalah", "pada",
    "the", "and", "or", "of", "to", "in", "is", "a",
];

/// Memecah teks menjadi kata huruf kecil. Tanda baca dianggap pemisah.
fn kata_kata(teks: &str) -> impl Iterator<Item = String> + '_ {
    teks.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
}

fn hitung(teks: &str, tanpa_stopword: bool) -> HashMap<String, usize> {
    let mut peta = HashMap::new();
    for kata in kata_kata(teks) {
        if tanpa_stopword && STOPWORD.contains(&kata.as_str()) {
            continue;
        }
        *peta.entry(kata).or_insert(0) += 1;
    }
    peta
}

/// Mengembalikan kata teratas: jumlah menurun, lalu abjad menaik (deterministik).
fn teratas(peta: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
    let mut semua: Vec<(&str, usize)> = peta.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    semua.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    semua.into_iter().take(n).collect()
}

fn baca(berkas: Option<&PathBuf>) -> std::io::Result<String> {
    match berkas {
        Some(path) => std::fs::read_to_string(path),
        None => {
            let mut buf = String::new();
            std::io::stdin().read_to_string(&mut buf)?;
            Ok(buf)
        }
    }
}

fn main() -> std::process::ExitCode {
    let args = Args::parse();

    let teks = match baca(args.berkas.as_ref()) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: gagal membaca input: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };

    let peta = hitung(&teks, args.tanpa_stopword);
    let total_kata: usize = peta.values().sum();

    println!("total kata   : {total_kata}");
    println!("kata unik    : {}", peta.len());
    println!();

    for (kata, jumlah) in teratas(&peta, args.teratas) {
        // Bar sederhana supaya besar frekuensi terlihat sekilas.
        let bar = "#".repeat(jumlah.min(40));
        println!("{kata:<20} {jumlah:>4} {bar}");
    }

    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memisahkan_tanda_baca() {
        let kata: Vec<String> = kata_kata("Halo, dunia! Halo.").collect();
        assert_eq!(kata, vec!["halo", "dunia", "halo"]);
    }

    #[test]
    fn menghitung_frekuensi() {
        let peta = hitung("halo dunia halo", false);
        assert_eq!(peta.get("halo"), Some(&2));
        assert_eq!(peta.get("dunia"), Some(&1));
    }

    #[test]
    fn membuang_stopword() {
        let peta = hitung("ini adalah tes dan tes", true);
        assert_eq!(peta.len(), 1);
        assert_eq!(peta.get("tes"), Some(&2));
    }

    #[test]
    fn urutan_teratas_stabil() {
        let peta = hitung("b a b c", false);
        let t = teratas(&peta, 2);
        assert_eq!(t[0], ("b", 2));
        assert_eq!(t[1], ("a", 1));
    }
}
