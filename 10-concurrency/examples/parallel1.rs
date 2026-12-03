//! # Lesson 10.05 — Memproses banyak pekerjaan secara paralel
//!
//! **Difficulty:** Lanjutan · **Fase:** 10-concurrency
//! **Konsep:** `chunks`, worker pool sederhana, hasil terurut, batas paralelisme
//! **Prasyarat:** `atomics1`
//! **Jalankan:** `cargo run --example parallel1`
//! **Hasil belajar:** kamu bisa memecah pekerjaan berat ke sejumlah thread sesuai
//! jumlah core, dan mengumpulkan hasilnya tanpa kehilangan urutan.
//!
//! ## Penjelasan
//!
//! Pola yang dipakai:
//!
//! 1. Tentukan jumlah worker = `available_parallelism()`.
//! 2. Bagi data menjadi `n` bagian (atau pakai channel sebagai antrean tugas).
//! 3. Setiap worker memproses bagiannya dan mengembalikan `(index, hasil)`.
//! 4. Kumpulkan, urutkan berdasarkan index, selesaikan.
//!
//! Untuk pola ini standard library sudah cukup. Bila butuh yang lebih kaya
//! (work stealing, `par_iter`), ekosistem `rayon` adalah pilihan umum — tapi
//! pahami dulu versi manualnya.
//!
//! **Catatan penting**: untuk kerja CPU-bound, menambah thread melebihi jumlah
//! core tidak mempercepat apa pun; untuk kerja I/O-bound, thread bukan alat yang
//! tepat (gunakan async, fase 11).
//!
//! Di contoh ini "pekerjaan berat" adalah fungsi CPU sederhana (`jumlah kuadrat`)
//! agar hasilnya deterministik dan bisa diverifikasi.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! jumlah worker : <jumlah core>
//! total         : <angka besar yang selalu sama di mesin apa pun>
//! verifikasi    : true
//! waktu         : <angka> ms
//! ```
//!
//! Nilai `jumlah worker` dan `waktu` berbeda di setiap mesin.
//!
//! ## Eksperimen
//!
//! 1. Paksa `worker = 1` lalu jalankan. Hasil sama, waktu biasanya lebih lama
//!    pada mesin multi-core (ukur dengan `Instant`).
//! 2. Ubah `chunk_size` sehingga jumlah bagian tidak habis dibagi jumlah worker.
//!    Kode tetap benar — pastikan tidak ada data yang hilang.
//! 3. Ganti fungsi kerja menjadi `std::thread::sleep` (I/O tiruan). Perhatikan
//!    bahwa paralelisme thread **tidak** banyak membantu bila kerja didominasi
//!    menunggu.
//!
//! ## Latihan
//!
//! Ubah contoh agar memakai channel sebagai antrean tugas (producer/consumer):
//! satu thread mengirim index tugas, beberapa worker mengambil dan mengirim
//! hasil. Bandingkan jumlah kode dengan versi `chunks`.
//!
//! ## Kesalahan umum
//!
//! Memakai `Arc<Mutex<Vec<Result>>>` lalu `push` dari semua worker. Itu benar
//! tapi boros: setiap push butuh lock. Lebih baik setiap worker mengembalikan
//! hasilnya lewat nilai kembalian closure (seperti contoh ini) atau channel —
//! tanpa lock sama sekali.

use std::thread;
use std::time::Instant;

/// "Kerja berat": jumlah kuadrat 1..=n.
fn kerja(n: u64) -> u64 {
    (1..=n).map(|x| x * x).sum()
}

fn main() {
    let data: Vec<u64> = (1..=100).collect();
    let worker = thread::available_parallelism().map_or(1, |n| n.get());
    println!("jumlah worker : {worker}");

    let mulai = Instant::now();

    // Bagi data menjadi bagian berukuran hampir sama.
    let ukuran = data.len().div_ceil(worker);
    let bagian: Vec<Vec<u64>> = data.chunks(ukuran.max(1)).map(|c| c.to_vec()).collect();

    // Spawn satu thread per bagian; setiap thread mengembalikan hasilnya.
    let handles: Vec<_> = bagian
        .into_iter()
        .enumerate()
        .map(|(index, potongan)| {
            thread::spawn(move || {
                let hasil: u64 = potongan.iter().map(|&n| kerja(n)).sum();
                (index, hasil)
            })
        })
        .collect();

    // Kumpulkan dan urutkan agar hasil deterministik.
    let mut hasil: Vec<(usize, u64)> = handles
        .into_iter()
        .map(|h| h.join().expect("worker gagal"))
        .collect();
    hasil.sort_by_key(|(i, _)| *i);

    let total: u64 = hasil.iter().map(|(_, v)| v).sum();
    println!("total         : {total}");

    // Verifikasi dengan perhitungan sekuensial.
    let harapan: u64 = data.iter().map(|&n| kerja(n)).sum();
    println!("verifikasi    : {}", total == harapan);
    println!("waktu         : {} ms", mulai.elapsed().as_millis());
}
