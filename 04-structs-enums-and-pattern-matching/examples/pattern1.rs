//! # Lesson 04.05 — Pattern matching lanjutan
//!
//! **Difficulty:** Menengah · **Fase:** 04-structs-enums-and-pattern-matching
//! **Konsep:** destructuring, `if let`, `let else`, `@` binding, nested pattern, guard
//! **Prasyarat:** `option1`
//! **Jalankan:** `cargo run --example pattern1`
//! **Hasil belajar:** kamu bisa membongkar data bersarang dalam satu pola, dan
//! memakai `let else` untuk membersihkan kode validasi.
//!
//! ## Penjelasan
//!
//! Pattern bisa muncul di `let`, parameter fungsi, `match`, `if let`, `while let`,
//! `for`, dan `let else`.
//!
//! | Bentuk | Contoh | Arti |
//! | --- | --- | --- |
//! | tuple | `let (a, b) = t;` | bongkar dua nilai |
//! | struct | `let Titik { x, y } = p;` | ambil field |
//! | rename | `let Titik { x: a, .. } = p;` | field `x` menjadi `a` |
//! | enum | `Ok(v)` / `Some(x)` | bongkar varian |
//! | range | `1..=5 => ...` | cocokkan rentang |
//! | or | `"ya" \| "y" => ...` | beberapa alternatif |
//! | `@` | `n @ 1..=5 => ...` | sekaligus mengikat nilai |
//! | guard | `x if x > 0 => ...` | syarat tambahan |
//!
//! `let else` (Rust 1.65+) berguna untuk *early return* yang bersih:
//!
//! ```text
//! let Some(x) = opsi else { return; };
//! // di sini `x` sudah pasti ada
//! ```
//!
//! Tanpa `let else`, pola yang sama butuh `match` bertingkat atau `unwrap`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! titik      : x=3 y=-2
//! status     : Ditolak karena: stok habis
//! kategori   : kecil (3)
//! perintah   : menyalin "a.txt" ke "b.txt"
//! proses     : 14
//! jumlah pop : 6
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ubah `1..=5` menjadi `1..5` dan panggil dengan `5`. Hasilnya masuk ke
//!    lengan `_` — range eksklusif tidak mencakup batas atas.
//! 2. Ganti `let Some(x) = opsi else { ... }` dengan `unwrap()` dan jalankan
//!    dengan `None`. Perhatikan perbedaan perilakunya: panic vs early return.
//! 3. Tambahkan lengan `n @ 6..=10` sebelum `_` dan cetak `n` untuk melihat cara
//!    `@` mengikat nilai sekaligus mencocokkan pola.
//!
//! ## Latihan
//!
//! Buat fungsi `fn ekstrak_kode(input: &str) -> Option<u32>` yang menerima
//! format `"ID-123"` memakai `split_once` + `strip_prefix`, lalu gunakan
//! `let else` di pemanggil untuk mencetak pesan error bila formatnya salah.
//!
//! ## Kesalahan umum
//!
//! Memakai `if let` untuk hal yang wajib ada — itu menyembunyikan kasus `None`.
//! Kalau kondisinya adalah prasyarat, `let else` lebih tepat karena memaksa
//! penanganan di jalur gagal. Sebaliknya, jangan memakai `let else` untuk logika
//! yang benar-benar bercabang dua; `match` lebih jelas.

#[derive(Debug)]
struct Titik {
    x: i32,
    y: i32,
}

#[derive(Debug)]
enum StatusPesanan {
    Menunggu,
    Dikirim { resi: String },
    Ditolak { alasan: String },
    Selesai(u32),
}

#[derive(Debug)]
enum Perintah {
    Salin { dari: String, ke: String },
    Hapus(String),
}

/// `let else` untuk early return yang bersih.
fn proses(nilai: Option<i32>) -> i32 {
    // Bila None, fungsi berhenti di sini dengan nilai 0.
    let Some(x) = nilai else {
        return 0;
    };
    // Mulai titik ini compiler tahu `x` ada.
    x * 2 + 4
}

fn main() {
    // Destructuring struct.
    let t = Titik { x: 3, y: -2 };
    let Titik { x, y } = t;
    println!("titik      : x={x} y={y}");

    // Nested pattern + rename field.
    let status = StatusPesanan::Ditolak {
        alasan: String::from("stok habis"),
    };
    match &status {
        StatusPesanan::Ditolak { alasan } => println!("status     : Ditolak karena: {alasan}"),
        StatusPesanan::Dikirim { resi } => println!("status     : Dikirim ({resi})"),
        StatusPesanan::Selesai(hari) => println!("status     : Selesai dalam {hari} hari"),
        StatusPesanan::Menunggu => println!("status     : Menunggu"),
    }

    // Varian lain dibangun di sini agar semua varian enum benar-benar dipakai
    // (dan `match` di atas terbukti lengkap/exhaustive).
    let _varian_lain = [
        StatusPesanan::Menunggu,
        StatusPesanan::Dikirim {
            resi: String::from("JNE123"),
        },
        StatusPesanan::Selesai(2),
    ];
    let _perintah_lain = Perintah::Hapus(String::from("lama.txt"));

    // `@` binding + range pattern.
    let angka = 3;
    let kategori = match angka {
        n @ 1..=5 => format!("kecil ({n})"),
        n @ 6..=10 => format!("sedang ({n})"),
        _ => String::from("besar"),
    };
    println!("kategori   : {kategori}");

    // Destructuring pada struct-like variant dengan beberapa field.
    let perintah = Perintah::Salin {
        dari: String::from("a.txt"),
        ke: String::from("b.txt"),
    };
    match perintah {
        Perintah::Salin { dari, ke } => println!("perintah   : menyalin {dari:?} ke {ke:?}"),
        Perintah::Hapus(target) => println!("perintah   : menghapus {target}"),
    }

    // `let else` mengembalikan 0 untuk None, 14 untuk Some(5).
    println!("proses     : {}", proses(Some(5)));

    // `while let` memproses sampai None.
    let mut tumpukan = vec![1, 2, 3];
    let mut jumlah = 0;
    while let Some(item) = tumpukan.pop() {
        jumlah += item;
    }
    println!("jumlah pop : {jumlah}");
}
