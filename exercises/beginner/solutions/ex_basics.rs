//! # Solusi Beginner 1 — Variabel, fungsi, kontrol alur
//!
//! **Jalankan:** `cargo run --example sol_ex_basics`
//! Bandingkan dengan usahamu sendiri; perhatikan gaya penulisan dan pengujiannya.

fn celsius_ke_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn fizzbuzz(n: u32) -> String {
    // `match` pada tuple membuat aturan kelipatan 15 eksplisit dan exhaustive.
    match (n % 3, n % 5) {
        (0, 0) => String::from("FizzBuzz"),
        (0, _) => String::from("Fizz"),
        (_, 0) => String::from("Buzz"),
        _ => n.to_string(),
    }
}

fn min_max(data: &[i32]) -> Option<(i32, i32)> {
    // `first()` memberi Option; setelah itu kita bisa memakai fold tanpa panic.
    let pertama = *data.first()?;
    let mut hasil = (pertama, pertama);
    for &x in data {
        if x < hasil.0 {
            hasil.0 = x;
        }
        if x > hasil.1 {
            hasil.1 = x;
        }
    }
    Some(hasil)
}

fn main() {
    for c in [0.0, 100.0, -40.0] {
        println!("{c:>6.1} °C = {:>6.1} °F", celsius_ke_fahrenheit(c));
    }

    for n in 1..=15 {
        print!("{} ", fizzbuzz(n));
    }
    println!();

    assert_eq!(min_max(&[3, 1, 2]), Some((1, 3)));
    assert_eq!(min_max(&[]), None);
    assert_eq!(fizzbuzz(15), "FizzBuzz");
    assert_eq!(fizzbuzz(7), "7");
    println!("min_max(&[3,1,2]) = {:?}", min_max(&[3, 1, 2]));
    println!("semua assert lolos");
}
