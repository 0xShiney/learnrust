//! # Solusi Intermediate 2 — Struct, enum, pattern matching
//!
//! **Jalankan:** `cargo run --example sol_ex_data`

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
        self.item
            .iter()
            .map(|i| i.harga * u32::from(i.jumlah))
            .sum()
    }

    fn tambah(&mut self, item: Item) {
        // `iter_mut().find` menghindari duplikasi nama tanpa HashMap tambahan.
        match self.item.iter_mut().find(|i| i.nama == item.nama) {
            Some(ada) => {
                // saturating_add: jumlah u8 tidak overflow saat digabung.
                ada.jumlah = ada.jumlah.saturating_add(item.jumlah);
                ada.harga = item.harga; // harga terbaru menang
            }
            None => self.item.push(item),
        }
    }

    fn hapus(&mut self, nama: &str) -> bool {
        let sebelum = self.item.len();
        self.item.retain(|i| i.nama != nama);
        self.item.len() != sebelum
    }

    fn ringkasan(&self) -> Vec<(String, u32)> {
        let mut hasil: Vec<(String, u32)> = self
            .item
            .iter()
            .filter(|i| i.jumlah > 0)
            .map(|i| (i.nama.clone(), i.harga * u32::from(i.jumlah)))
            .collect();
        hasil.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        hasil
    }
}

#[derive(Debug)]
enum Perintah {
    Tambah(Item),
    Hapus(String),
    Total,
}

fn jalankan(k: &mut Keranjang, p: Perintah) -> String {
    match p {
        Perintah::Tambah(item) => {
            let nama = item.nama.clone();
            k.tambah(item);
            format!("ditambahkan: {nama}")
        }
        Perintah::Hapus(nama) => {
            if k.hapus(&nama) {
                format!("dihapus: {nama}")
            } else {
                format!("tidak ada: {nama}")
            }
        }
        Perintah::Total => format!("total: Rp{}", k.total()),
    }
}

fn main() {
    let mut k = Keranjang::default();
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
    println!(
        "{}",
        jalankan(
            &mut k,
            Perintah::Tambah(Item {
                nama: String::from("kopi"),
                harga: 20_000,
                jumlah: 1
            })
        )
    );
    println!(
        "{}",
        jalankan(
            &mut k,
            Perintah::Tambah(Item {
                nama: String::from("teh"),
                harga: 10_000,
                jumlah: 1
            })
        )
    );

    assert_eq!(k.item.len(), 2);
    assert_eq!(k.total(), 70_000);
    println!("{}", jalankan(&mut k, Perintah::Total));
    println!("ringkasan: {:?}", k.ringkasan());
    println!("{}", jalankan(&mut k, Perintah::Hapus(String::from("teh"))));
    println!("total akhir: Rp{}", k.total());
}
