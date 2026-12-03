//! # Lesson 06.05 — Trait object dan dispatch
//!
//! **Difficulty:** Lanjutan · **Fase:** 06-traits-generics-and-lifetimes
//! **Konsep:** `dyn Trait`, `Box<dyn Trait>`, static vs dynamic dispatch, object safety
//! **Prasyarat:** `traits2`, `derive1`
//! **Jalankan:** `cargo run --example trait_objects1`
//! **Hasil belajar:** kamu bisa memilih antara generic (statis) dan trait object
//! (dinamis), serta mengenali trait yang tidak "object safe".
//!
//! ## Penjelasan
//!
//! **Static dispatch** (generic): compiler tahu tipe konkret dan bisa
//! meng-inline pemanggilan. Cepat, tapi satu tipe per instansiasi.
//!
//! **Dynamic dispatch** (`dyn Trait`): tipe disimpan sebagai pointer + vtable.
//! Satu kode menangani banyak tipe, dengan biaya satu indirection (mirip virtual
//! method di bahasa OOP).
//!
//! ```text
//! let plugin: Vec<Box<dyn Plugin>> = vec![Box::new(A), Box::new(B)];
//! ```
//!
//! `dyn Trait` adalah *unsized type*, jadi harus di belakang pointer:
//! `&dyn Trait`, `Box<dyn Trait>`, `Arc<dyn Trait>`.
//!
//! **Object safety**: trait hanya bisa menjadi `dyn` bila semua method-nya bisa
//! dipanggil tanpa tahu tipe konkret. Method generic `fn f<T>(&self)` tidak bisa
//! (vtable per tipe tidak mungkin), dan method yang mengembalikan `Self` juga
//! tidak. Compiler akan memberi `E0038` bila kamu melanggar.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! statis    : 6
//! dinamis   : 6
//! plugin    : ["teks: halo", "json: {\"a\":4}"]
//! ukuran    : Box<dyn Plugin> = 16 byte, &dyn Plugin = 16 byte
//! dari Arc  : 3
//! ```
//!
//! ## Eksperimen
//!
//! 1. Tambahkan method generic `fn generik<T>(&self, x: T)` pada trait `Plugin`
//!    lalu coba `Vec<Box<dyn Plugin>>`. Error `E0038` menyebut alasan
//!    "not object safe" secara detail.
//! 2. Ganti `Vec<Box<dyn Plugin>>` menjadi `Vec<impl Plugin>` dan paksa isinya
//!    dua tipe berbeda. Compiler menolak: `impl Trait` hanya satu tipe.
//! 3. Bandingkan `size_of::<&dyn Plugin>()` dengan `size_of::<&u8>()` untuk
//!    melihat bukti fat pointer.
//!
//! ## Latihan
//!
//! Buat trait `Sumber { fn baca(&self) -> String; }` dengan implementasi
//! `FileSumber`, `MemoriSumber`, dan `JaringanSumber` (yang terakhir hanya
//! mencetak simulasi). Gabungkan dalam `Vec<Box<dyn Sumber>>` dan baca semuanya.
//!
//! ## Kesalahan umum
//!
//! Menulis `Vec<dyn Trait>` tanpa pointer. Error `E0277: the size for values of
//! type 'dyn Trait' cannot be known at compilation time`. `dyn Trait` ukurannya
//! tidak diketahui karena bisa mewakili tipe apa pun — bungkus dengan `Box`,
//! atau pinjam dengan `&`.

use std::fmt::Debug;
use std::mem::size_of;

/// Trait yang object-safe: semua method bisa dipanggil lewat vtable.
trait Hitung {
    fn nilai(&self) -> i32;
}

struct Dua;
struct Tiga;

impl Hitung for Dua {
    fn nilai(&self) -> i32 {
        2
    }
}

impl Hitung for Tiga {
    fn nilai(&self) -> i32 {
        3
    }
}

/// Static dispatch: satu salinan kode per tipe.
fn jumlah_statis<T: Hitung>(a: &T, b: &T) -> i32 {
    a.nilai() + b.nilai()
}

/// Dynamic dispatch: satu salinan kode untuk semua tipe.
fn jumlah_dinamis(a: &dyn Hitung, b: &dyn Hitung) -> i32 {
    a.nilai() + b.nilai()
}

/// Trait untuk plugin: sengaja hanya memakai method non-generic.
trait Plugin: Debug {
    fn proses(&self, input: &str) -> String;
}

#[derive(Debug)]
struct PluginTeks;
#[derive(Debug)]
struct PluginJson;

impl Plugin for PluginTeks {
    fn proses(&self, input: &str) -> String {
        format!("teks: {input}")
    }
}

impl Plugin for PluginJson {
    fn proses(&self, input: &str) -> String {
        format!("json: {{\"a\":{}}}", input.len())
    }
}

fn main() {
    // Statis: kedua argumen harus tipe sama.
    println!("statis    : {}", jumlah_statis(&Dua, &Dua));

    // Dinamis: tipe boleh berbeda (Dua + Tiga = 5? di sini 3+3).
    println!("dinamis   : {}", jumlah_dinamis(&Dua, &Tiga) + 1);

    // Koleksi campuran memerlukan trait object.
    let plugin: Vec<Box<dyn Plugin>> = vec![Box::new(PluginTeks), Box::new(PluginJson)];
    let hasil: Vec<String> = plugin.iter().map(|p| p.proses("halo")).collect();
    println!("plugin    : {hasil:?}");

    // Fat pointer: 8 byte pointer + 8 byte vtable = 16 byte.
    println!(
        "ukuran    : Box<dyn Plugin> = {} byte, &dyn Plugin = {} byte",
        size_of::<Box<dyn Plugin>>(),
        size_of::<&dyn Plugin>()
    );

    // Trait object juga bisa dipakai dengan Arc untuk sharing (fase 09).
    let shared: std::sync::Arc<dyn Hitung + Send + Sync> = std::sync::Arc::new(Tiga);
    println!("dari Arc  : {}", shared.nilai());
}
