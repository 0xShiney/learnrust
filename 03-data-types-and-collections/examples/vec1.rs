//! # Lesson 03.01 — `Vec<T>`
//!
//! **Difficulty:** Menengah · **Fase:** 03-data-types-and-collections
//! **Konsep:** `Vec`, push/pop, indexing vs `get`, `retain`, `drain`, kapasitas
//! **Prasyarat:** fase 02 (`slices2`)
//! **Jalankan:** `cargo run --example vec1`
//! **Hasil belajar:** kamu bisa memakai `Vec` dengan aman dan tahu kapan
//! indexing akan panic.
//!
//! ## Penjelasan
//!
//! `Vec<T>` adalah array dinamis: elemennya tersimpan berurutan di heap, panjang
//! bisa bertambah. `push` menambah di akhir (amortized O(1)); menambah di depan
//! adalah O(n) sehingga lebih baik memakai `VecDeque`.
//!
//! Akses elemen:
//!
//! | Cara | Bila di luar batas | Kapan dipakai |
//! | --- | --- | --- |
//! | `v[i]` | panic | kamu yakin indeks valid |
//! | `v.get(i)` | `None` | indeks berasal dari input/komputasi |
//!
//! `Vec` punya kapasitas (memori teralokasi) dan panjang (elemen terisi).
//! `Vec::with_capacity(n)` menghindari realloc berulang saat jumlah elemen
//! sudah diketahui — optimasi kecil yang sering berguna.
//!
//! Operasi yang sering dipakai: `retain` (hapus berdasarkan predikat), `drain`
//! (ambil sambil mengosongkan), `dedup` (hapus duplikat **berurutan**), `split_off`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! awal       : [10, 20, 30] (len 3, cap 4)
//! setelah push: [10, 20, 30, 40]
//! pop        : Some(40) -> [10, 20, 30]
//! get(99)    : None
//! retain >15 : [20, 30]
//! drain semua: [20, 30] sisa []
//! dedup      : [1, 1, 2, 3]
//! kapasitas  : >= 100 (100)
//!   index 0 = 1
//!   index 1 = 1
//!   index 2 = 2
//!   index 3 = 3
//! ```
//!
//! Nilai kapasitas (`cap`) bergantung pada implementasi allocator dan versi
//! Rust; yang penting adalah `cap >= len`.
//!
//! ## Eksperimen
//!
//! 1. Ganti `data.get(99)` menjadi `data[99]` dan jalankan. Program panic dengan
//!    `index out of bounds: the len is 3 but the index is 99`.
//! 2. Buat `let v = vec![1; 5];` lalu `v.push(6)`. Semua elemen awal 1, dan
//!    panjang menjadi 6 — sintaks `vec![nilai; jumlah]`.
//! 3. Bandingkan waktu (kira-kira) `Vec::new()` + 100.000 `push` dengan
//!    `Vec::with_capacity(100_000)` + 100.000 `push` memakai `std::time::Instant`.
//!
//! ## Latihan
//!
//! Tulis `fn genap(v: &mut Vec<i32>)` yang menghapus semua bilangan ganjil
//! **tanpa** membuat `Vec` baru (gunakan `retain`), lalu panggil pada beberapa
//! data uji.
//!
//! ## Kesalahan umum
//!
//! Mengakses `v[i]` sebelum memastikan panjangnya, terutama di dalam loop
//! `while i <= v.len()` (seharusnya `<`). Ini penyebab panic paling sering
//! untuk pemula. Kebiasaan yang baik: pakai `for item in &v` atau `v.iter()`,
//! dan simpan hasil `v.len()` di variabel bila perlu.

fn main() {
    // vec! macro: literal Vec. Kapasitas awal bisa lebih dari panjang.
    let mut data = vec![10, 20, 30];
    println!(
        "awal       : {data:?} (len {}, cap {})",
        data.len(),
        data.capacity()
    );

    data.push(40);
    println!("setelah push: {data:?}");

    // `pop` mengembalikan Option karena Vec bisa kosong.
    let terakhir = data.pop();
    println!("pop        : {terakhir:?} -> {data:?}");

    // Akses aman: tidak panic.
    println!("get(99)    : {:?}", data.get(99));

    // `retain` menghapus elemen yang tidak memenuhi predikat, tanpa alokasi.
    data.retain(|&x| x > 15);
    println!("retain >15 : {data:?}");

    // `drain(..)` memindahkan semua elemen keluar; Vec menjadi kosong.
    let dikuras: Vec<i32> = std::mem::take(&mut data);
    println!("drain semua: {dikuras:?} sisa {data:?}");

    // `dedup` hanya menghapus duplikat yang berurutan.
    let mut angka = vec![1, 1, 2, 3];
    angka.dedup();
    println!("dedup      : {angka:?}");

    // Kapasitas awal memesan memori sekali, menghindari realloc berulang.
    let dengan_kapasitas: Vec<u8> = Vec::with_capacity(100);
    println!("kapasitas  : >= 100 ({})", dengan_kapasitas.capacity());

    // Iterasi dengan indeks memakai enumerate (bukan index manual).
    for (i, nilai) in angka.iter().enumerate() {
        println!("  index {i} = {nilai}");
    }
}
