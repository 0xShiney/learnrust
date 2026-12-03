//! # Lesson 02.06 — Scope referensi dan non-lexical lifetimes
//!
//! **Difficulty:** Menengah · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** masa hidup referensi, NLL, urutan borrow yang legal
//! **Prasyarat:** `borrowing2`
//! **Jalankan:** `cargo run --example borrowing3`
//! **Hasil belajar:** kamu bisa membaca error "borrow still in use" dan
//! menyelesaikannya dengan mempersempit scope, bukan dengan clone.
//!
//! ## Penjelasan
//!
//! Borrow checker modern (Rust 2018+, "non-lexical lifetimes") tidak memakai
//! kurung kurawal sebagai batas hidup referensi. Ia memakai **pemakaian terakhir**.
//!
//! Artinya, referensi yang dibuat di dalam blok bisa berhenti lebih awal, dan
//! referensi yang dibuat di blok luar tetap hidup selama masih dipakai. Ini
//! membuat banyak pola yang dulu ditolak sekarang legal:
//!
//! ```text
//! let mut v = vec![1];
//! let r = &v[0];        // borrow immutable
//! println!("{r}");      // pemakaian terakhir r
//! v.push(2);            // legal: r sudah tidak dipakai
//! ```
//!
//! Yang **tidak** legal adalah memakai referensi lagi **setelah** pemilik diubah:
//!
//! ```text
//! let mut v = vec![1];
//! let r = &v[0];
//! v.push(2);            // butuh &mut v
//! println!("{r}");      // E0502: r masih dipakai di sini
//! ```
//!
//! Ini bukan aturan sewenang-wenang: `push` mungkin mengalokasi ulang buffer,
//! membuat `r` menunjuk ke memori lama yang sudah dibebaskan. Itulah
//! use-after-free yang dicegah compiler.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! elemen pertama: 1
//! pertama       : 1
//! setelah push  : [1, 2, 3]
//! nilai terakhir: 3
//! posisi 3      : Some(2)
//! total         : 6
//! setelah push  : [1, 2, 3, 4] (panjang 4)
//! ```
//!
//! ## Eksperimen
//!
//! 1. Pindahkan `println!("elemen pertama: {pertama}");` ke baris setelah
//!    `v.push(2)`. Muncul `E0499`/`E0502`, lengkap dengan catatan "first borrow
//!    later used here" — di situlah pemakaian terakhirnya.
//! 2. Ganti `let pertama = v[0];` (menyalin `i32`, aman) menjadi
//!    `let pertama = &v[0];` lalu ulangi eksperimen 1. Salinan nilai tidak
//!    meminjam, referensi meminjam.
//! 3. Bungkus borrow dalam blok eksplisit `{ ... }` dan lihat bahwa error hilang
//!    tanpa mengubah urutan logika program.
//!
//! ## Latihan
//!
//! Buat fungsi `fn cari(v: &[&str], target: &str) -> Option<usize>` yang
//! mengembalikan indeks kemunculan pertama. Setelah memanggilnya, ubah isi
//! sebuah `Vec<&str>` milikmu dan pastikan compiler setuju bahwa borrow sudah
//! selesai sebelum mutasi.
//!
//! ## Kesalahan umum
//!
//! Mengira error hilang dengan menambahkan `mut` di mana-mana. `mut` bukan
//! solusi untuk konflik borrow; solusinya adalah urutan atau scope. Kalau pesan
//! error menyebut "borrowed as immutable ... as mutable", cari baris terakhir
//! yang memakai referensi immutable lalu pindahkan mutasi setelah baris itu.

fn pertama(v: &[i32]) -> i32 {
    // `v[0]` menyalin nilai (i32 Copy) sehingga tidak ada borrow yang tersisa.
    v[0]
}

/// Mencari nilai; mengembalikan indeks, bukan referensi.
/// Mengembalikan indeks menghindari lifetime pada signature (dibahas di
/// `lifetimes1`), dan sering lebih mudah dipakai.
fn cari(v: &[i32], target: i32) -> Option<usize> {
    v.iter().position(|&x| x == target)
}

fn main() {
    let mut v = vec![1];

    // Borrow immutable singkat. `v[0]` menyalin nilai karena i32 Copy.
    let nilai_awal = v[0];
    println!("elemen pertama: {nilai_awal}");

    // Pemanggilan fungsi yang menyalin nilai (tidak menyisakan borrow).
    println!("pertama       : {}", pertama(&v));

    // Mutasi setelah borrow selesai.
    v.push(2);
    v.push(3);
    println!("setelah push  : {v:?}");

    // Referensi yang hidup sampai akhir blok.
    {
        let terakhir = v.last().copied().unwrap_or_default();
        println!("nilai terakhir: {terakhir}");
    }

    // `cari` meminjam slice; setelah pemanggilan, `v` bebas dimutasi lagi.
    let posisi = cari(&v, 3);
    println!("posisi 3      : {posisi:?}");

    let total: i32 = v.iter().sum();
    println!("total         : {total}");

    // Bukti bahwa pinjaman sudah selesai: mutasi masih boleh.
    v.push(4);
    println!("setelah push  : {v:?} (panjang {})", v.len());
}
