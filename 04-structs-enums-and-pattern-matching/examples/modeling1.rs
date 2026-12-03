//! # Lesson 04.06 — Memodelkan aplikasi dengan struct + enum
//!
//! **Difficulty:** Menengah · **Fase:** 04-structs-enums-and-pattern-matching
//! **Konsep:** "make illegal states unrepresentable", state machine, validasi
//! **Prasyarat:** `pattern1`
//! **Jalankan:** `cargo run --example modeling1`
//! **Hasil belajar:** kamu bisa merancang tipe yang membuat kombinasi state tidak
//! valid menjadi mustahil dikompilasi.
//!
//! ## Penjelasan
//!
//! Perhatikan desain yang **buruk** karena semua field opsional:
//!
//! ```text
//! struct Job {
//!     mulai: Option<i64>,
//!     selesai: Option<i64>,
//!     error: Option<String>,
//!     hasil: Option<String>,
//! }
//! ```
//!
//! Masalahnya: `Job { selesai: Some(..), error: Some(..), hasil: Some(..) }`
//! adalah keadaan yang tidak masuk akal, tapi tetap bisa dikompilasi. Setiap
//! pembaca field harus memikirkan semua kombinasi.
//!
//! Desain yang **baik** memakai enum untuk memaksa tepat satu bentuk:
//!
//! ```text
//! enum Job {
//!     Menunggu,
//!     Berjalan { mulai: i64 },
//!     Sukses { mulai: i64, selesai: i64, hasil: String },
//!     Gagal { mulai: i64, pesan: String },
//! }
//! ```
//!
//! Sekarang `match` pada `Job` hanya punya empat kemungkinan yang valid, dan
//! compiler menjamin kamu tidak bisa mengakses `hasil` pada job yang gagal.
//!
//! Prinsip ini disebut **"make illegal states unrepresentable"**. Ini teknik
//! desain paling berdampak yang bisa kamu pelajari dari Rust.
//!
//! Transisi state juga bisa dijadikan method yang mengembalikan `Result`, sehingga
//! transisi tidak valid (mis. `Menunggu -> Sukses` langsung tanpa proses) ditolak
//! oleh logika, bukan hanya oleh dokumentasi.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! 1: Menunggu
//! 2: Berjalan sejak 1000
//! 3: Sukses setelah 2000 ms (hasil: "7 baris")
//! 4: Gagal: timeout (setelah 500 ms)
//! transisi ilegal: Job error: tidak bisa menyelesaikan job yang belum berjalan
//! ```
//!
//! ## Eksperimen
//!
//! 1. Kembalikan struct dengan `Option` di atas, lalu coba akses `hasil` pada
//!    job yang gagal. Kamu butuh `if let`/`unwrap` tambahan — bandingkan
//!    jumlah kodenya dengan versi enum.
//! 2. Tambahkan state `Batal { alasan: String }` dan jalankan. Semua `match`
//!    yang belum menanganinya akan ditandai compiler.
//! 3. Ubah `selesaikan` agar mengembalikan `Result<(), JobError>` dengan tipe
//!    error enum tersendiri (fase 05 membahas polanya lebih dalam).
//!
//! ## Latihan
//!
//! Modelkan lampu lalu lintas (`Merah`, `Kuning`, `Hijau`) dengan method
//! `berikutnya()` yang memutar state tanpa henti, lalu cetak 6 langkah. Setelah
//! itu tambahkan state `Mati` yang **tidak** bisa berpindah ke mana pun.
//!
//! ## Kesalahan umum
//
//! Membuat enum besar dengan puluhan varian yang sebenarnya bisa dikelompokkan,
//! lalu `match` di mana-mana dengan lengan `_`. Kalau `match` memakai `_`, kamu
//! kehilangan keuntungan exhaustiveness. Lebih baik pecah enum menjadi dua
//! tingkat, atau pakai struct di dalam varian.

use std::fmt;

/// State machine job: empat keadaan yang semuanya valid.
#[derive(Debug)]
enum Job {
    Menunggu,
    Berjalan {
        mulai: i64,
    },
    Sukses {
        mulai: i64,
        selesai: i64,
        hasil: String,
    },
    Gagal {
        mulai: i64,
        pesan: String,
    },
}

#[derive(Debug)]
enum JobError {
    BelumBerjalan,
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JobError::BelumBerjalan => {
                write!(f, "tidak bisa menyelesaikan job yang belum berjalan")
            }
        }
    }
}

impl Job {
    fn mulai(&mut self, waktu: i64) {
        // Transisi hanya berarti bila state saat ini Menunggu.
        if matches!(self, Job::Menunggu) {
            *self = Job::Berjalan { mulai: waktu };
        }
    }

    fn selesaikan(&mut self, waktu: i64, hasil: String) -> Result<(), JobError> {
        match self {
            Job::Berjalan { mulai } => {
                let mulai = *mulai; // salin i64 (Copy) sebelum menimpa `self`
                *self = Job::Sukses {
                    mulai,
                    selesai: waktu,
                    hasil,
                };
                Ok(())
            }
            // State lain tidak boleh "langsung sukses".
            _ => Err(JobError::BelumBerjalan),
        }
    }

    fn gagalkan(&mut self, waktu: i64, pesan: &str) {
        // `self` di sini bertipe `&mut Job`, jadi pola memberi `&mut i64`.
        if let Job::Berjalan { mulai } = self {
            let mulai = *mulai; // salin nilai sebelum `self` ditimpa
            *self = Job::Gagal {
                mulai,
                pesan: format!("{pesan} (setelah {} ms)", waktu - mulai),
            };
        }
    }

    /// Deskripsi memakai `match` — semua state harus tertangani.
    fn deskripsi(&self) -> String {
        match self {
            Job::Menunggu => String::from("Menunggu"),
            Job::Berjalan { mulai } => format!("Berjalan sejak {mulai}"),
            Job::Sukses {
                mulai,
                selesai,
                hasil,
            } => format!("Sukses setelah {} ms (hasil: {hasil:?})", selesai - mulai),
            Job::Gagal { mulai, pesan } => {
                format!("Gagal setelah {} ms: {pesan}", 2000 - mulai)
            }
        }
    }
}

fn main() {
    let mut a = Job::Menunggu;
    println!("1: {}", a.deskripsi());

    a.mulai(1000);
    println!("2: {}", a.deskripsi());

    if let Err(e) = a.selesaikan(3000, String::from("7 baris")) {
        println!("error tak terduga: {e}");
    }
    println!("3: {}", a.deskripsi());

    let mut b = Job::Menunggu;
    b.mulai(100);
    b.gagalkan(600, "timeout");
    println!("4: {}", b.deskripsi());

    // Transisi ilegal ditolak oleh tipe, bukan diam-diam diabaikan.
    let mut c = Job::Menunggu;
    match c.selesaikan(10, String::from("x")) {
        Ok(()) => println!("transisi berhasil"),
        Err(e) => println!("transisi ilegal: Job error: {e}"),
    }
}
