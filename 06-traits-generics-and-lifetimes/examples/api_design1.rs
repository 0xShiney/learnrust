//! # Lesson 06.07 — Desain API dengan trait standar
//!
//! **Difficulty:** Lanjutan · **Fase:** 06-traits-generics-and-lifetimes
//! **Konsep:** `&str` vs `AsRef<str>`, `Into`, `impl Trait`, builder pattern
//! **Prasyarat:** `associated_types1`
//! **Jalankan:** `cargo run --example api_design1`
//! **Hasil belajar:** kamu bisa merancang signature yang fleksibel tanpa
//! mengorbankan keterbacaan atau performa.
//!
//! ## Penjelasan
//!
//! Beberapa keputusan desain API yang sering muncul:
//!
//! | Kebutuhan | Signature yang disarankan |
//! | --- | --- |
//! | hanya membaca teks | `&str` |
//! | menerima `String`, `&str`, `Cow<'_, str>` | `impl AsRef<str>` |
//! | menerima dan menyimpan | `impl Into<String>` |
//! | mengembalikan iterator | `impl Iterator<Item = T>` |
//! | banyak parameter opsional | builder pattern |
//!
//! `&str` adalah pilihan default: paling sederhana, tidak menyalin, dan pemanggil
//! dengan `String` bisa langsung mengirim `&s`. Gunakan `AsRef<str>` hanya jika
//! kamu benar-benar menerima beberapa tipe teks sekaligus. Jangan menambah
//! fleksibilitas yang tidak dipakai — ia memperlambat compile dan memperumit
//! pesan error.
//!
//! **Builder pattern** menyelesaikan masalah fungsi dengan 7 parameter opsional.
//! Setiap method mengembalikan `self` sehingga bisa dirantai, dan `build()`
//! melakukan validasi terakhir.
//!
//! Sebaiknya API mengembalikan `Result` dengan error type konkret, menerima
//! parameter sempit (`&str`, `&[T]`), dan tidak memaksa pemanggil mengalokasi.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! &str        : 4 huruf
//! String      : 4 huruf
//! AsRef       : 4 huruf
//! into        : "Halo"
//! builder     : Klien { nama: "api", timeout: 3, retry: 1 }
//! builder err : "nama tidak boleh kosong"
//! iterator    : [1, 3, 5]
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti parameter `AsRef<str>` menjadi `&str` dan lihat pemanggilan mana yang
//!    masih bisa (hanya yang sudah `&str`).
//! 2. Tambahkan method builder `fn verbose(mut self) -> Self` lalu panggil
//!    sebelum `build()`. Tidak ada yang rusak — itulah keunggulan builder.
//! 3. Ubah `build` agar mengembalikan `Result<Klien, String>` dan cek bahwa
//!    setiap field divalidasi sebelum struct dibuat.
//!
//! ## Latihan
//!
//! Buat builder untuk `HttpRequest { url, method, timeout_ms, headers }` dengan
//! validasi: `url` wajib diawali `http`, `timeout` minimal 1 ms. Kembalikan error
//! enum, bukan `String`.
//!
//! ## Kesalahan umum
//!
//! Menulis parameter `&String` di API publik. Pemanggil dengan `String` harus
//! menulis `&s` (mudah), tapi pemanggil dengan `&str` harus mengalokasi `String`
//! dulu (mahal). `&str` lebih baik di hampir semua kasus.

/// Versi paling sederhana: pinjam teks.
fn panjang(s: &str) -> usize {
    s.chars().count()
}

/// Fleksibel: menerima `String`, `&str`, `Box<str>`, dan `Cow<'_, str>`.
fn panjang_asref(s: impl AsRef<str>) -> usize {
    s.as_ref().chars().count()
}

/// Mengambil kepemilikan: berguna bila nilai akan disimpan.
fn sapa(nama: impl Into<String>) -> String {
    format!("Halo, {}", nama.into())
}

/// Builder untuk struct dengan banyak parameter opsional.
#[derive(Debug)]
struct Klien {
    nama: String,
    timeout: u64,
    retry: u32,
}

struct KlienBuilder {
    nama: Option<String>,
    timeout: u64,
    retry: u32,
}

impl Klien {
    /// Ringkasan konfigurasi; method ini membaca semua field secara eksplisit.
    fn ringkas(&self) -> String {
        format!(
            "Klien {{ nama: {:?}, timeout: {}, retry: {} }}",
            self.nama, self.timeout, self.retry
        )
    }
}

impl KlienBuilder {
    fn baru() -> Self {
        Self {
            nama: None,
            timeout: 30,
            retry: 0,
        }
    }

    fn nama(mut self, nama: impl Into<String>) -> Self {
        self.nama = Some(nama.into());
        self
    }

    fn timeout(mut self, detik: u64) -> Self {
        self.timeout = detik;
        self
    }

    fn retry(mut self, n: u32) -> Self {
        self.retry = n;
        self
    }

    /// Validasi di akhir: satu tempat untuk semua aturan.
    fn build(self) -> Result<Klien, String> {
        let nama = self.nama.ok_or("nama tidak boleh kosong")?;
        if nama.trim().is_empty() {
            return Err(String::from("nama tidak boleh kosong"));
        }
        Ok(Klien {
            nama,
            timeout: self.timeout,
            retry: self.retry,
        })
    }
}

/// Mengembalikan iterator tanpa mengekspos tipe konkretnya.
fn ganjil(batas: i32) -> impl Iterator<Item = i32> {
    (1..=batas).filter(|x| x % 2 == 1)
}

fn main() {
    let milik = String::from("Halo");
    println!("&str        : {} huruf", panjang("Halo"));
    println!("String      : {} huruf", panjang(&milik));

    // AsRef menerima keduanya tanpa perlu menulis `&`.
    println!("AsRef       : {} huruf", panjang_asref(&milik));
    println!("into        : {:?}", sapa("Rust"));

    let klien = KlienBuilder::baru()
        .nama("api")
        .timeout(3)
        .retry(1)
        .build()
        .expect("konfigurasi valid");
    println!("builder     : {}", klien.ringkas());

    let gagal = KlienBuilder::baru().timeout(3).build();
    println!("builder err : {:?}", gagal.unwrap_err().as_str());

    let angka: Vec<i32> = ganjil(6).collect();
    println!("iterator    : {angka:?}");
}
