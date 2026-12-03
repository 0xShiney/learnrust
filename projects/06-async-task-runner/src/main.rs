//! Proyek 6 — Async task runner
//!
//! Menjalankan sekumpulan tugas async dengan batas konkurensi, timeout per
//! percobaan, dan retry. Tugas di sini **tiruan** (tanpa jaringan) supaya hasil
//! deterministik dan bisa dijalankan offline. Lihat `projects/README.md`.
//!
//! ```bash
//! cargo run --release --bin async-task-runner -- --konkuren 2 --retry 3
//! ```

use clap::Parser;
use std::time::{Duration, Instant};
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

#[derive(Parser, Debug)]
#[command(
    name = "async-task-runner",
    about = "Jalankan tugas async dengan batas konkurensi"
)]
struct Args {
    /// Jumlah tugas yang dijalankan (dibuat otomatis)
    #[arg(long, default_value_t = 6)]
    jumlah: usize,
    /// Maksimal tugas berjalan bersamaan
    #[arg(long, default_value_t = 2)]
    konkuren: usize,
    /// Maksimal percobaan per tugas (termasuk percobaan pertama)
    #[arg(long, default_value_t = 3)]
    retry: u32,
    /// Batas waktu per percobaan (milidetik)
    #[arg(long, default_value_t = 200)]
    timeout_ms: u64,
}

#[derive(Debug, Clone, Copy)]
enum Hasil {
    Sukses {
        id: usize,
        percobaan: u32,
    },
    Gagal {
        id: usize,
        percobaan: u32,
        alasan: &'static str,
    },
}

/// Tugas tiruan: tugas kelipatan 3 selalu gagal pada dua percobaan pertama.
/// Ini mensimulasikan kegagalan sementara (mis. 503 dari server).
async fn tugas(id: usize, percobaan: u32) -> Result<usize, &'static str> {
    sleep(Duration::from_millis(10 + (id as u64 % 3) * 5)).await;

    if id % 3 == 0 && percobaan < 3 {
        return Err("gagal sementara");
    }
    if id == 5 {
        // Tugas yang lambat: akan terkena timeout.
        sleep(Duration::from_millis(500)).await;
    }
    Ok(id)
}

async fn jalankan_satu(id: usize, retry: u32, timeout_ms: u64) -> Hasil {
    let mut percobaan = 1;
    loop {
        let batas = Duration::from_millis(timeout_ms);
        match timeout(batas, tugas(id, percobaan)).await {
            Ok(Ok(_)) => return Hasil::Sukses { id, percobaan },
            Ok(Err(_)) | Err(_) if percobaan < retry => {
                // Jeda kecil sebelum mencoba lagi; produksi memakai exponential
                // backoff + jitter agar tidak menyerbu server yang sama.
                sleep(Duration::from_millis(15)).await;
                percobaan += 1;
            }
            Ok(Err(alasan)) => {
                return Hasil::Gagal {
                    id,
                    percobaan,
                    alasan,
                };
            }
            Err(_) => {
                return Hasil::Gagal {
                    id,
                    percobaan,
                    alasan: "timeout",
                };
            }
        }
    }
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let args = Args::parse();

    if args.konkuren == 0 || args.retry == 0 {
        eprintln!("error: --konkuren dan --retry minimal 1");
        return std::process::ExitCode::FAILURE;
    }

    let mulai = Instant::now();
    let mut antrean: std::collections::VecDeque<usize> = (1..=args.jumlah).collect();
    let mut set = JoinSet::new();
    let mut hasil = Vec::new();

    // Isi slot awal.
    for _ in 0..args.konkuren {
        if let Some(id) = antrean.pop_front() {
            set.spawn(jalankan_satu(id, args.retry, args.timeout_ms));
        }
    }

    while let Some(selesai) = set.join_next().await {
        match selesai {
            Ok(h) => hasil.push(h),
            Err(e) => eprintln!("task panic/gagal: {e}"),
        }
        if let Some(id) = antrean.pop_front() {
            set.spawn(jalankan_satu(id, args.retry, args.timeout_ms));
        }
    }

    hasil.sort_by_key(|h| match h {
        Hasil::Sukses { id, .. } | Hasil::Gagal { id, .. } => *id,
    });

    let mut sukses = 0;
    for h in &hasil {
        match h {
            Hasil::Sukses { id, percobaan } => {
                sukses += 1;
                println!("tugas {id:<2} sukses pada percobaan {percobaan}");
            }
            Hasil::Gagal {
                id,
                percobaan,
                alasan,
            } => println!("tugas {id:<2} gagal setelah {percobaan} percobaan: {alasan}"),
        }
    }

    println!(
        "{} sukses, {} gagal, {} ms (konkuren {}, retry {})",
        sukses,
        hasil.len() - sukses,
        mulai.elapsed().as_millis(),
        args.konkuren,
        args.retry
    );

    if sukses == hasil.len() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tugas_kelipatan_tiga_perlu_retry() {
        // Percobaan 1 dan 2 gagal, percobaan 3 sukses.
        assert!(tugas(3, 1).await.is_err());
        assert!(tugas(3, 2).await.is_err());
        assert!(tugas(3, 3).await.is_ok());
    }

    #[tokio::test]
    async fn retry_menyelamatkan_kegagalan_sementara() {
        let hasil = jalankan_satu(3, 3, 1_000).await;
        assert!(matches!(
            hasil,
            Hasil::Sukses {
                id: 3,
                percobaan: 3
            }
        ));
    }

    #[tokio::test(start_paused = true)]
    async fn timeout_menghasilkan_gagal() {
        // Waktu virtual: sleep 500 ms benar-benar dilewati tanpa menunggu.
        let hasil = jalankan_satu(5, 1, 50).await;
        match hasil {
            Hasil::Gagal { alasan, .. } => assert_eq!(alasan, "timeout"),
            lain => panic!("seharusnya timeout, dapat {lain:?}"),
        }
    }
}
