# Rust Cheatsheet

Ringkasan sintaks yang paling sering dicari. Semua contoh mengikuti edition 2024.

## Variabel dan tipe

```rust
let x = 5;              // i32 (default)
let y: u8 = 5;
let mut z = 5; z += 1;  // butuh `mut`
const MAKS: u32 = 100;  // compile-time, butuh tipe
let (a, b) = (1, "dua"); // destructuring tuple
```

| Tipe | Keterangan |
| --- | --- |
| `i8..i128`, `u8..u128`, `isize`, `usize` | integer (default `i32`), `usize` untuk indeks |
| `f32`, `f64` | float (default `f64`) |
| `bool`, `char` | `char` = 4 byte Unicode scalar |
| `String` | heap, growable, `&str` untuk pinjaman |
| `Vec<T>`, `[T; N]`, `&[T]` | dinamis, array tetap, slice |
| `Option<T>`, `Result<T, E>` | tidak ada `null`; error eksplisit |
| `HashMap<K, V>`, `HashSet<T>`, `BTreeMap<K, V>` | koleksi |

## Kontrol alur

```rust
if x > 0 { } else if x == 0 { } else { }
let label = if x > 0 { "positif" } else { "bukan" }; // if sebagai ekspresi

match nilai {
    0 => "nol",
    1..=9 => "satuan",
    n if n < 0 => "negatif",
    _ => "lain",
}

'luar: loop {
    for i in 0..3 {
        if i == 1 { break 'luar; }   // label + break bernilai
    }
}

let Some(v) = opsi else { return };  // let-else
while let Some(v) = iterator.next() { }
```

## Fungsi, struct, enum

```rust
fn tambah(a: i32, b: i32) -> i32 { a + b }   // ekspresi terakhir = return

#[derive(Debug, Clone, PartialEq)]
struct Titik { x: f64, y: f64 }

impl Titik {
    fn baru(x: f64, y: f64) -> Self { Self { x, y } }  // associated fn
    fn panjang(&self) -> f64 { (self.x * self.x + self.y * self.y).sqrt() }
}

enum Bentuk { Persegi(f64), Lingkaran { jari: f64 } }
```

## Ownership dan borrow

```rust
let s = String::from("halo");
let t = s;                  // s dipindah (move); s tidak bisa dipakai
let u = t.clone();          // salinan dalam

fn hitung(s: &str) -> usize { s.len() }   // pinjam (immutable)
fn ubah(s: &mut String) { s.push('!'); }  // pinjam mutable (eksklusif)

// Aturan: banyak &T ATAU satu &mut T, tidak keduanya.
// Slice meminjam sebagian data:
let kata = &s[0..2];
```

## Trait dan generic

```rust
trait Ringkas { fn ringkas(&self) -> String; }

impl Ringkas for Titik {
    fn ringkas(&self) -> String { format!("({}, {})", self.x, self.y) }
}

fn cetak<T: Ringkas + std::fmt::Debug>(x: &T) { println!("{:?}", x); }
fn cetak2(x: &impl Ringkas) { }                 // impl Trait di argumen
fn buat() -> impl Ringkas { Titik::baru(0.0, 0.0) } // impl Trait di return

// Lifetime: output terikat pada input
fn pertama<'a>(a: &'a str, _b: &str) -> &'a str { a }
```

## Error handling

```rust
fn parse(s: &str) -> Result<i32, std::num::ParseIntError> { s.parse() }

fn rantai() -> Result<(), Box<dyn std::error::Error>> {
    let n: i32 = "42".parse()?;   // `?` mengubah error lewat From
    println!("{n}");
    Ok(())
}

let nilai = hasil.unwrap_or(default);
let nilai = hasil.unwrap_or_else(|e| { eprintln!("{e}"); 0 });
```

## Koleksi dan iterator

```rust
let v = vec![1, 2, 3];
v.iter().map(|x| x * 2).filter(|x| *x > 2).collect::<Vec<_>>();
v.iter().sum::<i32>();
v.iter().enumerate();
v.iter().any(|x| *x == 2);
v.iter().position(|x| *x == 3);   // Option<usize>

let mut m = std::collections::HashMap::new();
*m.entry(String::from("a")).or_insert(0) += 1;
```

## Smart pointer dan interior mutability

| Tipe | Kegunaan |
| --- | --- |
| `Box<T>` | alokasi heap, ukuran tetap, rekursi |
| `Rc<T>` / `Arc<T>` | kepemilikan bersama (single-thread / multi-thread) |
| `RefCell<T>` | mutasi lewat `&self` (runtime borrow check, single-thread) |
| `Mutex<T>` / `RwLock<T>` | mutasi bersama antar-thread |
| `Weak<T>` | referensi tanpa kepemilikan (hindari siklus) |

## Async

```rust
#[tokio::main]
async fn main() {
    let a = tokio::spawn(async { 1 });
    let b = async { 2 };
    let (x, y) = tokio::join!(a, b);      // tunggu bersamaan
    tokio::select! { _ = tokio::time::sleep(Duration::from_millis(1)) => {} }
    let v = b.await;
}
```

## Cargo

```bash
cargo new nama --bin
cargo run --example lesson1
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo doc --open
cargo tree -d          # dependency duplikat
cargo build --timings  # waktu kompilasi per crate
```
