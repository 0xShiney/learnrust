//! # Lesson 02.09 — Lifetime pada fungsi dan elision
//!
//! **Difficulty:** Lanjutan · **Fase:** 02-ownership-and-borrowing
//! **Konsep:** anotasi `'a`, lifetime elision, hubungan input-output
//! **Prasyarat:** `slices2`
//! **Jalankan:** `cargo run --example lifetimes1`
//! **Hasil belajar:** kamu bisa membaca dan menulis signature dengan lifetime,
//! serta tahu kapan anotasi wajib dan kapan compiler mengisinya sendiri.
//!
//! ## Penjelasan
//!
//! Lifetime adalah cara compiler memastikan **tidak ada referensi yang hidup
//! lebih lama dari datanya**. Ia tidak mengubah cara kerja program — semua
//! pemeriksaannya compile-time dan tidak ada biaya runtime.
//!
//! Sebagian besar waktu kamu tidak perlu menulisnya, karena *lifetime elision*:
//!
//! 1. Setiap parameter referensi mendapat lifetime sendiri.
//! 2. Jika ada tepat satu parameter referensi, output memakai lifetime itu.
//! 3. Jika ada `&self`/`&mut self`, output memakai lifetime `self`.
//!
//! Jadi `fn panjang(s: &str) -> usize` tidak perlu anotasi karena tidak
//! mengembalikan referensi.
//!
//! Anotasi **wajib** ketika fungsi mengembalikan referensi dan punya lebih dari
//! satu input referensi: compiler tidak bisa menebak referensi mana yang
//! dikembalikan.
//!
//! ```text
//! fn terpanjang<'a>(x: &'a str, y: &'a str) -> &'a str
//! ```
//!
//! Dibaca: "untuk suatu lifetime `'a`, fungsi menerima dua referensi yang
//! keduanya hidup minimal `'a`, dan mengembalikan referensi yang hidup `'a`".
//! Yang dipilih adalah **lifetime terpendek** dari argumen, sehingga hasilnya
//! selalu valid.
//!
//! `'static` adalah lifetime khusus: data yang hidup selama program, misalnya
//! string literal.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! terpanjang: belajar
//! sama?     : true
//! panjang a : 7
//! literal   : statis
//! kata terpanjang: sistem, panjang 6
//! ```
//!
//! ## Eksperimen
//!
//! 1. Hapus `<'a>` dan `'a` pada `terpanjang` (biarkan `&str`). Compiler memberi
//!    `E0106: missing lifetime specifier` disertai saran lengkap — baca saran
//!    itu, ia hampir selalu benar.
//! 2. Ubah signature menjadi `fn terpanjang<'a>(x: &'a str, y: &str) -> &'a str`
//!    dan kembalikan `y`. Error `E0621`/`E0515`: `y` tidak hidup selama `'a`.
//! 3. Tambahkan `fn panjang(s: &str) -> usize { s.len() }`. Tidak perlu anotasi
//!    karena output tidak mengandung referensi.
//!
//! ## Latihan
//!
//! Tulis `fn awalan<'a>(teks: &'a str, batas: &str) -> &'a str` yang
//! mengembalikan bagian `teks` sebelum kemunculan pertama `batas` (atau seluruh
//! `teks` jika tidak ada). Jelaskan di komentar kenapa `'a` hanya terikat ke
//! `teks`, bukan `batas`.
//!
//! ## Kesalahan umum
//!
//! Mengira lifetime adalah masa hidup variabel yang bisa diatur. Lifetime adalah
//! **anotasi hubungan**, bukan pengaturan. Kamu tidak bisa "memperpanjang" umur
//! data dengan menulis `'static`; kamu hanya memberi tahu compiler hubungan
//! antar-referensi. Kalau data tidak hidup cukup lama, satu-satunya solusi
//! adalah memindahkan kepemilikannya (`String` alih-alih `&str`).

/// Tanpa lifetime: output bukan referensi, jadi tidak ada yang perlu dihubungkan.
fn panjang(s: &str) -> usize {
    s.len()
}

/// Dengan lifetime: output adalah salah satu dari dua input.
fn terpanjang<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// `'static`: mengembalikan data yang hidup selama program.
fn label() -> &'static str {
    "statis"
}

/// Kombinasi: satu referensi output, dua input, anotasi eksplisit.
fn kata_terpanjang(kalimat: &str) -> Option<&str> {
    kalimat.split_whitespace().max_by_key(|k| k.len())
}

fn main() {
    let a = String::from("belajar");
    let b = "rust";

    // `a` dan `b` sama-sama hidup melewati pemanggilan, jadi aman.
    let hasil = terpanjang(&a, b);
    println!("terpanjang: {hasil}");

    // Perbandingan pointer: hasil menunjuk ke salah satu input, bukan salinan.
    let sama = std::ptr::eq(hasil, a.as_str());
    println!("sama?     : {sama}");
    println!("panjang a : {}", panjang(&a));

    println!("literal   : {}", label());

    let kalimat = String::from("rust itu bahasa sistem yang aman");
    match kata_terpanjang(&kalimat) {
        // `max_by_key` mengembalikan elemen terakhir bila ada nilai sama besar,
        // jadi "bahasa" dan "sistem" (6 huruf) -> yang terpilih "sistem".
        Some(k) => println!("kata terpanjang: {k}, panjang {}", k.len()),
        None => println!("kalimat kosong"),
    }
}
