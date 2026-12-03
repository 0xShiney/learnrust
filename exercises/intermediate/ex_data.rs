//! # Latihan Intermediate 2 — Struct, enum, pattern matching
//!
//! **Tingkat:** Menengah · **Prasyarat:** fase 04
//! **Jalankan:** `cargo run --example ex_data`
//! **Solusi:** `exercises/intermediate/solutions/ex_data.rs`
//!
//! ## Tugas
//!
//! Modelkan keranjang belanja:
//!
//! ```text
//! struct Item { nama: String, harga: u32, jumlah: u8 }
//! struct Keranjang { item: Vec<Item> }
//! ```
//!
//! 1. `total(&self) -> u32` — jumlah `harga * jumlah` (u32, satuan rupiah).
//! 2. `tambah(&mut self, item: Item)` — gabungkan bila nama sama (tambahkan
//!    jumlahnya), jika tidak push.
//! 3. `ringkasan(&self) -> Vec<(String, u32)>` — (nama, subtotal) hanya untuk
//!    item berjumlah > 0, urut subtotal menurun.
//! 4. Enum `Perintah { Tambah(Item), Hapus(String), Total }` dan fungsi
//!    `jalankan(&mut Keranjang, Perintah) -> String` yang mengeksekusinya.

#[derive(Debug, Clone)]
struct Item {
    nama: String,
    harga: u32,
    jumlah: u8,
}

#[derive(Debug, Default)]
struct Keranjang {
    item: Vec<Item>,
}

impl Keranjang {
    fn total(&self) -> u32 {
        // TODO
        0
    }

    fn tambah(&mut self, item: Item) {
        // TODO: gabungkan bila nama sama.
        self.item.push(item);
    }

    fn ringkasan(&self) -> Vec<(String, u32)> {
        // TODO
        Vec::new()
    }
}

#[derive(Debug)]
enum Perintah {
    Tambah(Item),
    Hapus(String),
    Total,
}

fn jalankan(k: &mut Keranjang, p: Perintah) -> String {
    // TODO: match pada Perintah.
    let _ = (k, p);
    String::from("belum diimplementasikan")
}

fn main() {
    let mut k = Keranjang::default();

    // Pemakaian langsung (bukan lewat enum) supaya API struct ini jelas.
    k.tambah(Item {
        nama: String::from("teh"),
        harga: 10_000,
        jumlah: 1,
    });
    for it in &k.item {
        println!("item: {} x{} @ Rp{}", it.nama, it.jumlah, it.harga);
    }
    println!("total langsung: {}", k.total());
    // Varian `Hapus` disiapkan untuk kamu implementasikan di `jalankan`.
    let belum_dipakai = Perintah::Hapus(String::from("teh"));
    if let Perintah::Hapus(nama) = &belum_dipakai {
        println!("(todo) hapus: {nama}");
    }
    println!(
        "{}",
        jalankan(
            &mut k,
            Perintah::Tambah(Item {
                nama: String::from("kopi"),
                harga: 20_000,
                jumlah: 2
            })
        )
    );
    if let Perintah::Tambah(it) = Perintah::Tambah(Item {
        nama: String::from("contoh"),
        harga: 1,
        jumlah: 1,
    }) {
        println!("varian tambah: {}", it.nama);
    }
    println!("{}", jalankan(&mut k, Perintah::Total));
    println!("ringkasan: {:?}", k.ringkasan());
}
