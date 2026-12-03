//! Proyek 5 — Concurrent file processor
//!
//! Membaca banyak berkas dengan worker thread, menghitung ukuran dan hash
//! isinya, lalu menampilkan ringkasan terurut. Pipeline:
//! `main -> channel pekerjaan -> N worker -> channel hasil -> main`.
//! Lihat `projects/README.md`.
//!
//! ```bash
//! cargo run --release --bin concurrent-file-processor -- src --pekerja 4
//! ```

use clap::Parser;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Parser, Debug)]
#[command(
    name = "concurrent-file-processor",
    about = "Hitung ukuran dan hash berkas secara paralel"
)]
struct Args {
    /// Direktori yang diproses
    #[arg(default_value = ".")]
    direktori: PathBuf,
    /// Jumlah worker thread
    #[arg(long, default_value_t = 4)]
    pekerja: usize,
    /// Tampilkan sekian berkas terbesar
    #[arg(long, default_value_t = 5)]
    teratas: usize,
}

const LEWATI: [&str; 4] = ["target", ".git", "node_modules", ".cargo"];

#[derive(Debug, Clone)]
struct Hasil {
    path: PathBuf,
    ukuran: u64,
    hash: u64,
}

/// Pencarian rekursif sederhana; hanya mengambil berkas (bukan direktori).
fn kumpulkan_berkas(dir: &PathBuf, keluar: &mut Vec<PathBuf>) {
    let Ok(entri) = std::fs::read_dir(dir) else {
        return;
    };
    for entri in entri.flatten() {
        let path = entri.path();
        let nama = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        if LEWATI.contains(&nama.as_str()) || nama.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            kumpulkan_berkas(&path, keluar);
        } else if path.is_file() {
            keluar.push(path);
        }
    }
}

/// FNV-1a 64-bit: cukup untuk membandingkan isi berkas dalam latihan ini.
/// Untuk keperluan keamanan gunakan SHA-256 (crate `sha2`).
fn fnv1a(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn proses_satu(path: PathBuf) -> Option<Hasil> {
    let data = std::fs::read(&path).ok()?;
    Some(Hasil {
        ukuran: data.len() as u64,
        hash: fnv1a(&data),
        path,
    })
}

fn main() -> std::process::ExitCode {
    let args = Args::parse();

    if !args.direktori.is_dir() {
        eprintln!("error: {} bukan direktori", args.direktori.display());
        return std::process::ExitCode::FAILURE;
    }
    if args.pekerja == 0 {
        eprintln!("error: --pekerja minimal 1");
        return std::process::ExitCode::FAILURE;
    }

    let mulai = Instant::now();

    let mut berkas = Vec::new();
    kumpulkan_berkas(&args.direktori, &mut berkas);

    if berkas.is_empty() {
        println!("tidak ada berkas di {}", args.direktori.display());
        return std::process::ExitCode::SUCCESS;
    }

    let (kirim_kerja, terima_kerja) = mpsc::channel::<PathBuf>();
    let terima_kerja: Arc<Mutex<Receiver<PathBuf>>> = Arc::new(Mutex::new(terima_kerja));
    let (kirim_hasil, terima_hasil) = mpsc::channel::<Hasil>();

    // 1. Produsen: kirim semua path ke channel pekerjaan.
    let jumlah = berkas.len();
    for path in berkas {
        if kirim_kerja.send(path).is_err() {
            break;
        }
    }
    drop(kirim_kerja); // menutup channel -> worker berhenti setelah antrean habis

    // 2. Worker: ambil path sampai channel kosong.
    std::thread::scope(|scope| {
        for _ in 0..args.pekerja {
            let rx = Arc::clone(&terima_kerja);
            let tx = kirim_hasil.clone();
            scope.spawn(move || {
                loop {
                    let path = {
                        let guard = match rx.lock() {
                            Ok(g) => g,
                            Err(poison) => poison.into_inner(),
                        };
                        match guard.recv() {
                            Ok(p) => p,
                            Err(_) => break,
                        }
                    };
                    if let Some(hasil) = proses_satu(path)
                        && tx.send(hasil).is_err()
                    {
                        break;
                    }
                }
            });
        }
    });

    // 3. Konsumen: main mengumpulkan hasil. `scope` di atas sudah join semua
    // worker, jadi channel hasil pasti sudah tertutup di sini.
    drop(kirim_hasil);
    let mut hasil: Vec<Hasil> = terima_hasil.into_iter().collect();
    hasil.sort_by(|a, b| b.ukuran.cmp(&a.ukuran).then_with(|| a.path.cmp(&b.path)));

    let total_byte: u64 = hasil.iter().map(|h| h.ukuran).sum();

    println!(
        "{jumlah} berkas, {} byte, {} worker, {} ms",
        total_byte,
        args.pekerja,
        mulai.elapsed().as_millis()
    );
    println!("{:-<60}", "");
    for h in hasil.iter().take(args.teratas) {
        println!(
            "{:>8} byte  {:016x}  {}",
            h.ukuran,
            h.hash,
            h.path.display()
        );
    }

    // Berkas dengan isi identik punya hash sama: deteksi duplikat sederhana.
    let mut terlihat = std::collections::HashMap::new();
    let mut duplikat = 0;
    for h in &hasil {
        if terlihat.insert(h.hash, &h.path).is_some() {
            duplikat += 1;
        }
    }
    if duplikat > 0 {
        println!("{duplikat} berkas berisi sama dengan berkas lain");
    }

    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv_konsisten() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), fnv1a(b"a"));
        assert_ne!(fnv1a(b"abc"), fnv1a(b"abd"));
    }

    #[test]
    fn proses_berkas_kecil() {
        let path = std::env::temp_dir().join(format!("cfp-{}.txt", std::process::id()));
        std::fs::write(&path, b"halo").expect("tulis");
        let hasil = proses_satu(path.clone()).expect("hasil");
        assert_eq!(hasil.ukuran, 4);
        assert_eq!(hasil.hash, fnv1a(b"halo"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn berkas_hilang_mengembalikan_none() {
        let path = std::env::temp_dir().join("cfp-tidak-ada-xyz.txt");
        assert!(proses_satu(path).is_none());
    }
}
