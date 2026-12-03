//! # Lesson 12.04 — Timeout, retry, dan backoff
//!
//! **Difficulty:** Menengah–Lanjutan · **Fase:** 12-networking
//! **Konsep:** error sementara vs permanen, exponential backoff, jitter, batas percobaan
//! **Prasyarat:** `http_client1`
//! **Jalankan:** `cargo run --example retry1`
//! **Butuh jaringan?** Tidak; kegagalan disimulasikan supaya hasilnya deterministik.
//! **Hasil belajar:** kamu bisa menulis loop retry yang tidak memperburuk masalah
//! server dan tidak berputar selamanya.
//!
//! ## Penjelasan
//!
//! Aturan retry yang baik:
//!
//! 1. **Hanya retry error sementara**: timeout, koneksi ditolak, 429, 502/503.
//!    Jangan retry 400/401/404 — hasilnya akan sama.
//! 2. **Batasi jumlah percobaan** (mis. 3-5) dan total waktu.
//! 3. **Backoff**: jeda makin panjang (`100ms, 200ms, 400ms, ...`).
//! 4. **Jitter**: tambahkan variasi acak agar semua client tidak menyerbu
//!    bersamaan setelah gangguan.
//! 5. **Idempoten**: retry hanya aman untuk operasi yang boleh diulang.
//!    Mengulang `POST /pesanan` bisa membuat pesanan ganda.
//!
//! `std::time::Instant` dipakai untuk menghormati batas waktu total.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! percobaan 1: gagal sementara -> tunggu 20 ms
//! percobaan 2: gagal sementara -> tunggu 40 ms
//! percobaan 3: berhasil
//! total percobaan: 3, waktu ~60 ms
//! ---
//! percobaan 1: gagal permanen -> berhenti
//! error: input tidak valid (tidak di-retry)
//! ---
//! batas percobaan tercapai setelah 3 kali
//!
//! Setiap blok diakhiri baris `hasil: ...` / `error: ...` sesuai kasus yang
//! sedang dijalankan.
//! ```
//!
//! Angka waktu bergantung mesin.
//!
//! ## Eksperimen
//!
//! 1. Ubah `maks_percobaan` menjadi 5 dan amati backoff makin panjang.
//! 2. Hapus pengecekan `ErrorJaringan::Permanen` sehingga error permanen juga
//!    di-retry. Perhatikan waktu terbuang dan pesan error yang menyesatkan.
//! 3. Tambahkan jitter sederhana: `jeda + (percobaan * 7 % 13) ms` dan bandingkan
//!    urutan jeda.
//!
//! ## Latihan
//!
//! Buat fungsi `fn panggil_api(percobaan_ke: u32) -> Result<String, ErrorJaringan>`
//! yang gagal untuk 2 percobaan pertama dan sukses setelahnya, lalu hubungkan ke
//! `jalankan_dengan_retry`. Cetak kapan setiap percobaan terjadi.
//!
//! ## Kesalahan umum
//!
//! Retry tanpa backoff di dalam loop `for _ in 0..1000`. Saat server sedang
//! kelebihan beban, ini menambah beban dan memperlambat pemulihan (thundering
//! herd). Selalu pakai backoff + batas percobaan + batas waktu total.

use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug)]
enum ErrorJaringan {
    /// Layak dicoba ulang (timeout, 503, koneksi terputus).
    Sementara,
    /// Tidak akan berubah dengan percobaan ulang (400, 401, format salah).
    Permanen(String),
}

/// Simulasi panggilan jaringan: gagal sementara selama `gagal_pertama` percobaan.
fn panggil(percobaan: u32, gagal_pertama: u32, permanen: bool) -> Result<String, ErrorJaringan> {
    thread::sleep(Duration::from_millis(5));
    if permanen {
        return Err(ErrorJaringan::Permanen(String::from("input tidak valid")));
    }
    if percobaan <= gagal_pertama {
        Err(ErrorJaringan::Sementara)
    } else {
        Ok(String::from("data dari server"))
    }
}

/// Loop retry dengan exponential backoff dan batas waktu total.
fn jalankan_dengan_retry<F>(maks_percobaan: u32, mut f: F) -> Result<String, String>
where
    F: FnMut(u32) -> Result<String, ErrorJaringan>,
{
    let mulai = Instant::now();
    let batas_total = Duration::from_millis(500);
    let mut jeda = Duration::from_millis(20);

    for percobaan in 1..=maks_percobaan {
        match f(percobaan) {
            Ok(hasil) => {
                println!("percobaan {percobaan}: berhasil");
                println!(
                    "total percobaan: {percobaan}, waktu ~{} ms",
                    mulai.elapsed().as_millis()
                );
                return Ok(hasil);
            }
            Err(ErrorJaringan::Permanen(pesan)) => {
                println!("percobaan {percobaan}: gagal permanen -> berhenti");
                return Err(format!("error: {pesan} (tidak di-retry)"));
            }
            Err(ErrorJaringan::Sementara) => {
                if percobaan == maks_percobaan || mulai.elapsed() + jeda > batas_total {
                    return Err(format!("batas percobaan tercapai setelah {percobaan} kali"));
                }
                println!(
                    "percobaan {percobaan}: gagal sementara -> tunggu {} ms",
                    jeda.as_millis()
                );
                thread::sleep(jeda);
                // Backoff: jeda berlipat setiap percobaan.
                jeda *= 2;
            }
        }
    }
    Err(String::from("tidak pernah berhasil"))
}

fn main() {
    // 1. Gagal dua kali, lalu berhasil.
    let hasil = jalankan_dengan_retry(5, |n| panggil(n, 2, false));
    println!("hasil: {hasil:?}");
    println!("---");

    // 2. Error permanen: berhenti segera.
    let hasil = jalankan_dengan_retry(5, |n| panggil(n, 0, true));
    println!("{hasil:?}");
    println!("---");

    // 3. Selalu gagal sementara: batas percobaan tercapai.
    let hasil = jalankan_dengan_retry(3, |n| panggil(n, 99, false));
    println!("{hasil:?}");
}
