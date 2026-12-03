//! # Solusi Beginner 2 — Koleksi dan iterator
//!
//! **Jalankan:** `cargo run --example sol_ex_collections`

use std::collections::{HashMap, HashSet};

fn statistik(data: &[f64]) -> Option<(f64, f64, f64)> {
    if data.is_empty() {
        return None;
    }
    // `fold` sekali jalan: hindari tiga traversal terpisah.
    let (min, max, total) = data.iter().fold(
        (f64::INFINITY, f64::NEG_INFINITY, 0.0),
        |(mn, mx, t), &x| (mn.min(x), mx.max(x), t + x),
    );
    Some((min, max, total / data.len() as f64))
}

fn frekuensi(kata: &[&str]) -> Vec<(String, usize)> {
    let mut peta: HashMap<&str, usize> = HashMap::new();
    for k in kata {
        *peta.entry(k).or_insert(0) += 1;
    }

    let mut hasil: Vec<(String, usize)> =
        peta.into_iter().map(|(k, n)| (k.to_string(), n)).collect();

    // Urutkan: jumlah menurun, lalu kata menaik (stable & deterministik).
    hasil.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    hasil
}

fn unik(data: &[i32]) -> Vec<i32> {
    let set: HashSet<i32> = data.iter().copied().collect();
    let mut v: Vec<i32> = set.into_iter().collect();
    v.sort_unstable();
    v
}

fn main() {
    assert_eq!(statistik(&[2.0, 4.0, 9.0]), Some((2.0, 9.0, 5.0)));
    assert_eq!(statistik(&[]), None);

    let f = frekuensi(&["b", "a", "b", "c", "a", "b"]);
    assert_eq!(f[0], (String::from("b"), 3));
    assert_eq!(f[1], (String::from("a"), 2));

    assert_eq!(unik(&[3, 1, 3, 2]), vec![1, 2, 3]);

    println!("statistik  : {:?}", statistik(&[2.0, 4.0, 9.0]));
    println!("frekuensi  : {f:?}");
    println!("unik       : {:?}", unik(&[3, 1, 3, 2]));
    println!("semua assert lolos");
}
