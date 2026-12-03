//! Proyek 2 — File search
//!
//! Mencari sebuah teks di dalam semua berkas pada sebuah direktori (rekursif),
//! dengan opsi case-insensitive dan batas hasil. Lihat `projects/README.md`.
//!
//! ```bash
//! cargo run --bin file-search -- . "fn main" --maks 5
//! ```

use clap::Parser;
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
#[command(
    name = "file-search",
    about = "Cari teks di dalam berkas secara rekursif"
)]
struct Args {
    /// Teks yang dicari (substring biasa, bukan regex)
    pola: String,
    /// Direktori awal pencarian
    #[arg(default_value = ".")]
    direktori: PathBuf,
    /// Abaikan perbedaan huruf besar/kecil
    #[arg(short = 'i', long)]
    abaikan_besar_kecil: bool,
    /// Berhenti setelah sekian hasil
    #[arg(long, default_value_t = 100)]
    maks: usize,
}

/// Direktori yang dilewati: isinya besar dan tidak informatif untuk pencarian kode.
const LEWATI: [&str; 4] = ["target", ".git", "node_modules", ".cargo"];

#[derive(Debug, Default)]
struct Statistik {
    berkas_dipindai: usize,
    berkas_terbaca_gagal: usize,
    baris_cocok: usize,
}

fn cocok(baris: &str, pola: &str, abaikan_besar_kecil: bool) -> bool {
    if abaikan_besar_kecil {
        baris.to_lowercase().contains(&pola.to_lowercase())
    } else {
        baris.contains(pola)
    }
}

fn cetak_cocok(path: &Path, nomor: usize, baris: &str) {
    // Baris panjang dipotong agar output tetap terbaca.
    let isi: String = baris.trim_end().chars().take(160).collect();
    println!("{}:{nomor}:{isi}", path.display());
}

fn telusuri(
    dir: &Path,
    pola: &str,
    abaikan_besar_kecil: bool,
    maks: usize,
    stat: &mut Statistik,
) -> std::io::Result<bool> {
    // `true` berarti batas hasil sudah tercapai dan penelusuran harus berhenti.
    let mut entri: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entri.sort();

    for path in entri {
        if stat.baris_cocok >= maks {
            return Ok(true);
        }

        let nama = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if LEWATI.contains(&nama) || nama.starts_with('.') {
            continue;
        }

        if path.is_dir() {
            if telusuri(&path, pola, abaikan_besar_kecil, maks, stat)? {
                return Ok(true);
            }
            continue;
        }

        // Hanya berkas teks yang masuk akal; baca gagal dilewati dengan sopan.
        let Ok(isi) = std::fs::read_to_string(&path) else {
            stat.berkas_terbaca_gagal += 1;
            continue;
        };
        stat.berkas_dipindai += 1;

        for (i, baris) in isi.lines().enumerate() {
            if cocok(baris, pola, abaikan_besar_kecil) {
                cetak_cocok(&path, i + 1, baris);
                stat.baris_cocok += 1;
                if stat.baris_cocok >= maks {
                    return Ok(true);
                }
            }
        }
    }

    Ok(false)
}

fn main() -> std::process::ExitCode {
    let args = Args::parse();

    if !args.direktori.is_dir() {
        eprintln!("error: {} bukan direktori", args.direktori.display());
        return std::process::ExitCode::FAILURE;
    }

    let mut stat = Statistik::default();
    match telusuri(
        &args.direktori,
        &args.pola,
        args.abaikan_besar_kecil,
        args.maks,
        &mut stat,
    ) {
        Ok(_) => {
            eprintln!(
                "{} hasil di {} berkas ({} berkas dipindai, {} dilewati karena bukan teks)",
                stat.baris_cocok,
                args.direktori.display(),
                stat.berkas_dipindai,
                stat.berkas_terbaca_gagal
            );
            if stat.baris_cocok == 0 {
                std::process::ExitCode::FAILURE
            } else {
                std::process::ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("error: gagal membaca {}: {e}", args.direktori.display());
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cocok_sensitif_huruf() {
        assert!(cocok("fn main() {", "fn main", false));
        assert!(!cocok("FN MAIN() {", "fn main", false));
    }

    #[test]
    fn cocok_case_insensitive() {
        assert!(cocok("FN MAIN() {", "fn main", true));
    }

    #[test]
    fn menelusuri_direktori_sementara() {
        let root = std::env::temp_dir().join(format!("file-search-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("sub")).expect("buat dir");
        std::fs::write(root.join("a.txt"), "halo dunia\nbaris dua\n").expect("tulis");
        std::fs::write(root.join("sub/b.txt"), "tidak ada\n").expect("tulis");

        let mut stat = Statistik::default();
        let berhenti = telusuri(&root, "dunia", false, 10, &mut stat).expect("telusuri");

        assert!(!berhenti);
        assert_eq!(stat.baris_cocok, 1);
        assert_eq!(stat.berkas_dipindai, 2);

        let _ = std::fs::remove_dir_all(&root);
    }
}
