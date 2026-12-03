# Fase 09 — Memori dan Smart Pointer

Rust memberi kamu tipe yang mengekspresikan strategi kepemilikan yang lebih
rumit: berbagi (`Rc`, `Arc`), mutasi di balik referensi immutable (`Cell`,
`RefCell`), dan heap indirection (`Box`).

> **Prasyarat:** fase 02 (ownership) dan fase 06 (trait).

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/box1.rs`](examples/box1.rs) | `box1` | `Box<T>`, recursive type, dyn di heap |
| 2 | [`examples/rc1.rs`](examples/rc1.rs) | `rc1` | `Rc<T>`, shared ownership, `strong_count` |
| 3 | [`examples/refcell1.rs`](examples/refcell1.rs) | `refcell1` | `RefCell<T>`, interior mutability, `borrow` panic |
| 4 | [`examples/rc_refcell1.rs`](examples/rc_refcell1.rs) | `rc_refcell1` | kombinasi `Rc<RefCell<T>>` |
| 5 | [`examples/weak1.rs`](examples/weak1.rs) | `weak1` | reference cycle, `Weak<T>`, `upgrade` |
| 6 | [`examples/deref_drop1.rs`](examples/deref_drop1.rs) | `deref_drop1` | `Deref`, `Drop`, urutan drop |
| 7 | [`examples/mutex_arc1.rs`](examples/mutex_arc1.rs) | `mutex_arc1` | `Arc<Mutex<T>>` sebagai shared mutable state |

```bash
cargo run --example box1
cargo run --example rc_refcell1
```

## Kapan memakai apa

| Kebutuhan | Tipe | Catatan |
| --- | --- | --- |
| heap satu nilai, ukuran rekursif | `Box<T>` | satu pemilik |
| banyak pemilik, single-thread | `Rc<T>` | tidak thread-safe |
| banyak pemilik, multi-thread | `Arc<T>` | atomik, sedikit lebih mahal |
| mutasi di balik `&` | `Cell<T>` (Copy) / `RefCell<T>` | satu thread |
| shared mutable state antar-thread | `Arc<Mutex<T>>` | lock saat akses |
| shared mutable state, banyak pembaca | `Arc<RwLock<T>>` | read-write lock |
| referensi "tidak memiliki" | `Weak<T>` | untuk memutus siklus |

**Peringatan penting**: smart pointer bukan default. Sebagian besar kode Rust
tidak butuh satu pun dari tipe di atas. Kalau borrow checker menolak, pertanyaan
pertama seharusnya "bagaimana mengubah desainnya", bukan "pointer apa yang bisa
menembus aturan ini".

`RefCell` memindahkan pemeriksaan borrow dari compile-time ke runtime. Kalau
salah, kamu mendapat **panic**, bukan error kompilasi.

## Checklist progres

- [ ] `box1` — bisa membuat linked list/recursive enum dengan `Box`
- [ ] `rc1` — bisa menjelaskan `strong_count` bertambah/berkurang
- [ ] `refcell1` — bisa memicu dan memperbaiki panic `already borrowed`
- [ ] `rc_refcell1` — bisa membuat dua pemilik yang sama-sama bisa mengubah nilai
- [ ] `weak1` — bisa memutus reference cycle dan membuktikan memori dibebaskan
- [ ] `deref_drop1` — bisa menjelaskan urutan drop dan `Deref` coercion
- [ ] `mutex_arc1` — bisa membagi counter mutable antar-thread dengan aman

Lanjut: [`../10-concurrency/README.md`](../10-concurrency/README.md)
