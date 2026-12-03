//! DEMONSTRASI ERROR — file ini TIDAK boleh berhasil dikompilasi.
//!
//! Error yang diharapkan: E0597 (borrowed value does not live long enough).
//! Lihat `README.md` di direktori ini.
//!
//! Cara mencoba:
//!   rustc --edition 2024 dangling_reference.rs -o /tmp/out

fn main() {
    let referensi;

    {
        // `s` hanya hidup di dalam blok ini.
        let s = String::from("sementara");

        // ERROR: `s` dibebaskan di akhir blok, referensinya akan menggantung.
        referensi = &s;
    }

    println!("{referensi}");
}
