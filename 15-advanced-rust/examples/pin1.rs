//! # Lesson 15.04 — `Pin` dan `Unpin`
//!
//! **Difficulty:** Lanjutan · **Fase:** 15-advanced-rust
//! **Konsep:** self-referential, `Pin<P>`, `Unpin`, `Box::pin`, kenapa async butuh Pin
//! **Prasyarat:** fase 11 (`tokio3` memakai `Box::pin`)
//! **Jalankan:** `cargo run --example pin1`
//! **Hasil belajar:** kamu bisa menjelaskan kenapa future di-pin, dan tahu kapan
//! kamu sendiri perlu memikirkannya (jarang!).
//!
//! ## Penjelasan
//!
//! Fungsi `async` dikompilasi menjadi **state machine** yang bisa menyimpan
//! referensi ke field-nya sendiri. Contoh: variabel lokal yang dipinjam oleh
//! `.await` berikutnya.
//!
//! Kalau struct seperti itu **dipindah** di memori setelah mulai dieksekusi,
//! referensi internalnya menunjuk alamat lama → undefined behavior. Rust
//! menyelesaikannya dengan `Pin`:
//!
//! > `Pin<&mut T>` memberi jaminan: "T tidak akan dipindahkan lagi selama
//! > pinjaman ini hidup".
//!
//! `Unpin` adalah trait penanda otomatis untuk tipe yang **aman dipindah** meski
//! sudah dipin. Semua tipe biasa (`i32`, `String`, struct tanpa self-reference)
//! adalah `Unpin`; karena itu `Pin<&mut i32>` praktis tidak berguna (kamu tetap
//! bisa memindahkannya lewat `get_mut`).
//!
//! Untuk future, kamu biasanya hanya perlu:
//!
//! - `Box::pin(future)` → future yang dipin di heap,
//! - `tokio::pin!(future)` → pin di stack (tanpa alokasi),
//! - atau tak melakukan apa pun karena `tokio::spawn`/`await` sudah menanganinya.
//!
//! `Pin` **bukan** bagian dari pekerjaan sehari-hari, kecuali kamu menulis
//! library async/future manual atau mengimplementasikan `Stream`.
//!
//! ## Output yang diharapkan
//!
//! ```text
//! i32 Unpin?    : true
//! String Unpin? : true
//! pin box       : 42
//! pin stack     : 7
//! future hasil  : "selesai"
//! ```
//!
//! ## Eksperimen
//!
//! 1. Ganti `Box::pin(nilai)` dengan `Pin::new(&mut nilai)` untuk tipe `i32` —
//!    berhasil karena `i32: Unpin`.
//! 2. Buat struct `struct TidakUnpin { _p: PhantomPinned }` lalu coba
//!    `Pin::new(&mut x)`; error menjelaskan `Unpin` tidak terpenuhi.
//! 3. Ganti `tokio::pin!(f)` dengan menyimpan future di `Vec` biasa lalu memanggil
//!    `.await` setelah di-push — compiler akan mengeluh butuh pin.
//!
//! ## Latihan
//!
//! Buat future manual `struct TigaLangkah { sisa: u8 }` yang mengimplementasikan
//! `Future<Output = u8>` (langsung selesai), lalu jalankan dengan `Box::pin` dan
//! `.await` di dalam `#[tokio::main]`. Tujuan latihan: memahami kontrak
//! `poll`/`Context`.
//!
//! ## Kesalahan umum
//!
//! Berpikir `Pin` mencegah semua pemindahan. `Pin<&mut T>` hanya membatasi
//! pemindahan lewat API yang aman; untuk `T: Unpin` pemindahan tetap boleh.
//! Selain itu, `Pin<Box<T>>` **tidak** mengalokasi baru setiap kali di-await —
//! alokasinya terjadi sekali saat `Box::pin`.

use std::marker::PhantomPinned;
use std::pin::Pin;

/// Tipe yang sengaja **tidak** Unpin: memaksa pemakaian Pin.
struct TidakUnpin {
    nilai: u32,
    /// `PhantomPinned` menghapus implementasi `Unpin` otomatis.
    _pinned: PhantomPinned,
}

impl TidakUnpin {
    fn baru(nilai: u32) -> Self {
        Self {
            nilai,
            _pinned: PhantomPinned,
        }
    }
}

/// Memeriksa apakah tipe mengimplementasikan `Unpin` (cek di compile-time).
/// `Default` dipakai supaya parameter `T` benar-benar dipakai di badan fungsi.
fn apakah_unpin<T: Unpin + Default>() -> bool {
    let _contoh = T::default();
    true
}

#[tokio::main]
async fn main() {
    println!("i32 Unpin?    : {}", apakah_unpin::<i32>());
    println!("String Unpin? : {}", apakah_unpin::<String>());

    // 1. Pin di heap: alamat stabil, aman meski tipe !Unpin.
    let dipin: Pin<Box<TidakUnpin>> = Box::pin(TidakUnpin::baru(42));
    // Akses field lewat `as_ref()` karena Pin<Box<T>> tidak bisa di-deref-move.
    println!("pin box       : {}", dipin.as_ref().get_ref().nilai);

    // 2. Pin di stack dengan makro tokio (tanpa alokasi heap).
    let mut nilai = 7u32;
    {
        let dipin_stack = Pin::new(&mut nilai);
        println!("pin stack     : {}", *dipin_stack.as_ref().get_ref());
    }

    // 3. Future yang di-pin: contoh paling nyata sehari-hari.
    let future = async {
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        "selesai"
    };
    tokio::pin!(future); // setara Box::pin tapi di stack
    println!("future hasil  : {:?}", future.await);
}
