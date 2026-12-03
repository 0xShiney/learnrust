//! Utilitas teks sederhana.
//!
//! Modul ini dipakai di lesson collections, testing, dan project word counter.
//!
//! ```
//! use rust_learning_lab::text::slugify;
//!
//! assert_eq!(slugify("Belajar Rust: Dasar!"), "belajar-rust-dasar");
//! ```

use std::collections::HashMap;

/// Menghitung jumlah kata. Kata dipisahkan oleh whitespace apa pun.
///
/// ```
/// use rust_learning_lab::text::word_count;
///
/// assert_eq!(word_count("  satu dua\ttiga\nempat "), 4);
/// assert_eq!(word_count(""), 0);
/// ```
pub fn word_count(input: &str) -> usize {
    input.split_whitespace().count()
}

/// Menghitung frekuensi kemunculan setiap kata (case-insensitive).
///
/// ```
/// use rust_learning_lab::text::word_frequencies;
///
/// let freqs = word_frequencies("Rust itu cepat, rust itu aman");
/// assert_eq!(freqs["rust"], 2);
/// assert_eq!(freqs["itu"], 2);
/// ```
pub fn word_frequencies(input: &str) -> HashMap<String, usize> {
    let mut freqs = HashMap::new();
    for word in input.split_whitespace() {
        // `.to_lowercase()` menghasilkan String baru, lalu `entry` menghindari
        // dua kali lookup (get lalu insert).
        let key = word
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if key.is_empty() {
            continue;
        }
        *freqs.entry(key).or_insert(0) += 1;
    }
    freqs
}

/// Mengubah judul menjadi slug URL: huruf kecil, dipisahkan tanda minus.
///
/// ```
/// use rust_learning_lab::text::slugify;
///
/// assert_eq!(slugify("  Halo   Dunia  "), "halo-dunia");
/// assert_eq!(slugify("Rust 2024 edition"), "rust-2024-edition");
/// ```
pub fn slugify(input: &str) -> String {
    let mut slug = String::with_capacity(input.len());
    let mut last_was_dash = true; // true -> hindari minus di awal

    for ch in input.chars() {
        if ch.is_alphanumeric() {
            // `extend` menerima iterator char; `to_lowercase()` bisa >1 char.
            slug.extend(ch.to_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
    }

    // Buang minus di akhir, jika ada.
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_count_menangani_string_kosong() {
        assert_eq!(word_count(""), 0);
        assert_eq!(word_count("   \n\t "), 0);
    }

    #[test]
    fn word_frequencies_case_insensitive() {
        let freqs = word_frequencies("Rust, rust! RUST?");
        assert_eq!(freqs.get("rust"), Some(&3));
    }

    #[test]
    fn slugify_membersihkan_tanda_baca() {
        assert_eq!(slugify("Hello, World -- Rust!"), "hello-world-rust");
        assert_eq!(slugify("!!!"), "");
    }
}
