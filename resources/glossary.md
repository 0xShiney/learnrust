# Glossary

Istilah Rust dan sistem, dijelaskan dalam satu-dua kalimat. Diurutkan A–Z.

**Ownership** — Aturan bahwa setiap nilai punya tepat satu pemilik; saat pemilik
keluar dari scope, nilainya di-*drop* (dealokasi). Inti keamanan memori Rust
tanpa garbage collector.

**Borrow** — Meminjam nilai tanpa memindahkan kepemilikan. `&T` (banyak,
read-only) atau `&mut T` (satu, eksklusif).

**Lifetime** — Rentang waktu sebuah referensi valid. Ditulis `'a`; elidasi
membuatnya sering tidak perlu ditulis.

**Move** — Memindahkan kepemilikan; variabel lama tidak bisa dipakai lagi.

**Copy** — Tipe yang disalin otomatis saat di-assign (`i32`, `bool`, `char`,
`&T`). Semua tipe `Copy` juga harus `Clone`.

**Clone** — Salinan eksplisit (bisa mahal).

**Drop** — Trait yang dijalankan saat nilai dibuang. Juga dipanggil saat panic.

**Trait** — Sekumpulan perilaku (mirip interface). Bisa punya implementasi
default.

**Trait object** — `dyn Trait`, dispatch dinamis lewat vtable. Ukuran tidak
diketahui saat compile, jadi harus di belakang pointer (`Box<dyn Trait>`).

**Monomorphization** — Proses compiler membuat versi konkret kode generic untuk
setiap tipe yang dipakai. Hasilnya cepat, tapi bisa memperbesar binary.

**Generic** — Parameter tipe (`fn f<T>(x: T)`) yang diperiksa saat compile.

**Iterator** — Trait `next() -> Option<Self::Item>`; lazy, dan menghasilkan kode
secepat loop manual.

**Closure** — Fungsi anonim yang bisa menangkap variabel sekitar (`|x| x + 1`).

**Result / Option** — Enum untuk error dan ketiadaan nilai; menggantikan
`null`/exception sebagai alur normal.

**`?` operator** — Meneruskan error ke pemanggil, mengubahnya lewat `From`.

**panic!** — Menghentikan thread karena bug yang tidak bisa dipulihkan. Bukan
untuk error yang wajar.

**unsafe** — Blok yang membuka lima kemampuan tambahan (raw pointer, `unsafe fn`,
`static mut`, field `union`, impl trait `unsafe`). Butuh kontrak manual.

**UB (undefined behavior)** — Perilaku yang tidak dijamin compiler; boleh
menghasilkan apa saja. Miri membantu mendeteksinya.

**FFI** — Foreign Function Interface; memanggil kode C (atau sebaliknya) dengan
`extern "C"` dan layout `repr(C)`.

**Send / Sync** — Penanda otomatis: `Send` = aman dipindah antar-thread; `Sync` =
aman dipinjam bersama antar-thread.

**Future** — Nilai yang selesai nanti; dijalankan oleh executor lewat `poll`.

**Executor / runtime** — Yang menjalankan future (mis. Tokio): reactor IO +
scheduler task.

**Task** — Future yang dijadwalkan runtime (`tokio::spawn`), berjalan konkuren
(bukan paralel kecuali multi-thread).

**Concurrency vs parallelism** — Konkuren: banyak tugas berjalan bergantian;
paralel: benar-benar bersamaan di beberapa core.

**Backpressure** — Kemampuan memperlambat produsen ketika konsumen lambat; kunci
agar memori tidak meledak.

**Semaphore** — Pembatas jumlah operasi bersamaan.

**Stream** — Seperti iterator tapi async (`Stream<Item = T>`).

**Pin** — Jaminan bahwa nilai tidak dipindah lagi; dibutuhkan future yang
self-referential.

**Zero-cost abstraction** — Abstraksi (iterator, generic) yang dikompilasi
menjadi kode seefisien versi manual.

**Crate** — Unit kompilasi; `lib` atau `bin`. Satu package bisa berisi beberapa
crate target.

**Package / workspace** — Package: satu `Cargo.toml` dengan banyak target.
Workspace: kumpulan package yang berbagi `target/` dan `Cargo.lock`.

**Feature flag** — Flag compile-time untuk dependency (`features = [...]`) agar
binary kecil dan kompatibel.

**Edition** — Versi aturan bahasa (2015/2018/2021/2024). Satu compiler bisa
mengompilasi semua edition.

**MSRV** — Minimum Supported Rust Version; versi compiler terendah yang didukung.

**NLL** — Non-Lexical Lifetimes: borrow checker modern yang mengakhiri pinjaman
saat pemakaian terakhir, bukan di akhir blok.

**Interior mutability** — Mutasi lewat `&self` memakai `Cell`/`RefCell`/`Mutex`.

**Poisoned lock** — `Mutex` yang pemiliknya panic; akses berikutnya mendapat
`Err`. Bisa dipulihkan dengan `into_inner()`.

**.await** — Titik tunggu pada future; hanya boleh di dalam fungsi `async`.

**blocking** — Kerja CPU/IO sinkron di dalam async; harus `spawn_blocking` agar
tidak menghentikan runtime.
