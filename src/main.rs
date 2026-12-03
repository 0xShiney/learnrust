//! Binary utama: "navigator" kecil untuk repository latihan ini.
//!
//! Jalankan dengan `cargo run`. Binary ini tidak mengajar konsep baru; ia hanya
//! mencetak daftar perintah dan fase yang tersedia supaya kamu tidak perlu
//! menghafal nama file.

fn main() {
    let phases = [
        ("00-setup", "Instalasi, tooling, dan alur kerja"),
        (
            "01-fundamentals",
            "Variabel, tipe data, fungsi, control flow",
        ),
        (
            "02-ownership-and-borrowing",
            "Ownership, borrowing, slices, lifetime",
        ),
        (
            "03-data-types-and-collections",
            "Vec, HashMap, HashSet, iterator",
        ),
        (
            "04-structs-enums-and-pattern-matching",
            "Struct, enum, Option, match",
        ),
        (
            "05-error-handling",
            "Result, ?, error kustom, anyhow, thiserror",
        ),
        (
            "06-traits-generics-and-lifetimes",
            "Generic, trait, dyn, dispatch",
        ),
        ("07-modules-and-crates", "Modul, visibilitas, lib vs bin"),
        (
            "08-testing-and-debugging",
            "Unit/integration test, dbg!, tracing",
        ),
        (
            "09-memory-and-smart-pointers",
            "Box, Rc, RefCell, Weak, Mutex",
        ),
        ("10-concurrency", "Thread, channel, atomic, shared state"),
        (
            "11-async-and-tokio",
            "Async, future, runtime, tokio (16 lesson)",
        ),
        ("12-networking", "TCP, UDP, HTTP client/server, retry"),
        ("13-databases", "sqlx, pool, transaksi, repository"),
        ("14-web-development", "Axum, REST, middleware, testing"),
        (
            "15-advanced-rust",
            "Macro, Pin, unsafe, FFI, layout, benchmark",
        ),
    ];

    println!("rust-learning-lab {}", env!("CARGO_PKG_VERSION"));
    println!("{}", "=".repeat(52));

    // Argumen opsional: nomor fase (mis. `lab 11` atau `lab 07`).
    let filter = std::env::args().nth(1);
    let cocok = |dir: &str| match &filter {
        Some(f) => dir.starts_with(f.as_str()) || dir.starts_with(&format!("0{f}")),
        None => true,
    };

    match &filter {
        Some(f) => println!("\nFase belajar (filter: {f}):"),
        None => println!("\nFase belajar:"),
    }

    let mut ketemu = false;
    for (dir, title) in phases {
        if cocok(dir) {
            ketemu = true;
            println!("  {dir:<38} {title}");
        }
    }
    if !ketemu {
        println!("  (tidak ada fase yang cocok dengan {filter:?})");
    }

    println!("\nPerintah penting:");
    println!("  cargo run --example hello1          # jalankan satu lesson");
    println!("  cargo test --examples               # test yang ada di lesson");
    println!("  cargo test --doc                    # doc test di src/lib.rs");
    println!("  cargo fmt                           # rapikan format");
    println!("  cargo clippy --all-targets          # cek lint");
    println!("  cargo doc --no-deps --open          # buka dokumentasi crate");
    println!("  cargo run --bin cli-calculator      # jalankan proyek 01");
    println!("\nBuka README.md untuk kurikulum lengkap dan checklist progres.");
}
