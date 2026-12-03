//! # Solusi Intermediate 1 — Ownership, borrow, slice
//!
//! **Jalankan:** `cargo run --example sol_ex_ownership`

fn ambil_terakhir(v: &mut Vec<String>) -> Option<String> {
    // `pop` memindahkan kepemilikan elemen terakhir keluar dari Vec — tanpa clone.
    v.pop()
}

/// Elidasi lifetime: output terikat pada input `teks` (satu-satunya referensi),
/// jadi tidak perlu menulis `<'a>`.
fn tanpa_spasi(teks: &str) -> &str {
    match teks.find(' ') {
        Some(i) => &teks[i + 1..],
        None => teks,
    }
}

fn kata_terpanjang(teks: &str) -> Option<&str> {
    // `max_by_key` mengembalikan elemen terakhir yang bernilai maksimum, jadi
    // untuk seri kita perlu aturan "yang pertama". Solusi: bandingkan manual.
    let mut terbaik: Option<&str> = None;
    for kata in teks.split_whitespace() {
        match terbaik {
            Some(t) if t.chars().count() >= kata.chars().count() => {}
            _ => terbaik = Some(kata),
        }
    }
    terbaik
}

fn jumlah_kata(teks: &str) -> usize {
    teks.split_whitespace().count()
}

fn main() {
    let mut v = vec![String::from("a"), String::from("b")];
    assert_eq!(ambil_terakhir(&mut v), Some(String::from("b")));
    assert_eq!(v.len(), 1);
    assert_eq!(ambil_terakhir(&mut v), Some(String::from("a")));
    assert_eq!(ambil_terakhir(&mut v), None);

    assert_eq!(tanpa_spasi("halo dunia"), "dunia");
    assert_eq!(tanpa_spasi("tanpaspasi"), "tanpaspasi");

    assert_eq!(kata_terpanjang("aku belajar rust"), Some("belajar"));
    // Seri: kata pertama yang menang.
    assert_eq!(kata_terpanjang("aa bb"), Some("aa"));
    assert_eq!(kata_terpanjang("   "), None);

    assert_eq!(jumlah_kata("  satu dua  tiga "), 3);

    println!("terakhir   : ambil semua berhasil");
    println!("tanpa_spasi: {:?}", tanpa_spasi("halo dunia"));
    println!("terpanjang : {:?}", kata_terpanjang("aku belajar rust"));
    println!("jumlah     : {}", jumlah_kata("aku belajar rust"));
}
