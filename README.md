# Rust Learning Lab

Laboratorium belajar Rust dari **nol sampai lanjutan**, berisi lesson yang bisa
dijalankan, latihan bersolusi, 10 proyek, dan materi referensi. Semua contoh
dikompilasi dan dijalankan sebagai bagian dari validasi repo ini.

Penjelasan ditulis dalam **Bahasa Indonesia**; kata kunci, istilah teknis, dan
identifier tetap dalam bahasa Inggris supaya kamu terbiasa dengan dokumentasi
asli.

> **Baca sebagai website.** Materi yang sama tersedia sebagai situs dokumentasi
> dengan pencarian, daftar isi, dan pelacak progres per lesson: jalankan
> `bun install && bun run dev` lalu buka <http://localhost:4321>. Halaman
> dokumentasinya ada di `/docs`, dan seluruh lesson dihasilkan langsung dari
> berkas `.rs` di repo ini.

## Apa yang ada di sini

```text
00-setup/        instalasi, perintah cargo, anatomi proyek
01-fundamentals/             variabel, tipe, string, fungsi, kontrol alur, IO   (10 lesson)
02-ownership-and-borrowing/  ownership, borrow, slice, lifetime, compile-fail    (10 lesson)
03-data-types-and-collections/ Vec, HashMap, HashSet, iterator, sorting         (7 lesson)
04-structs-enums-and-pattern-matching/ struct, enum, Option, pattern, modeling  (6 lesson)
05-error-handling/           Result, ?, error enum, anyhow/thiserror, panic     (5 lesson)
06-traits-generics-and-lifetimes/ generic, trait, trait object, associated type (7 lesson)
07-modules-and-crates/       modul, path, visibilitas, library crate            (3 lesson)
08-testing-and-debugging/    unit/integration/doc test, async test, dbg         (4 lesson)
09-memory-and-smart-pointers/ Box, Rc, RefCell, Rc<RefCell>, Weak, Deref/Drop   (7 lesson)
10-concurrency/              thread, channel, shared state, atomic, parallel    (6 lesson)
11-async-and-tokio/          future, await, spawn, join/select, timer, channel  (16 lesson)
12-networking/               TCP, UDP, HTTP client/server, retry                (5 lesson)
13-databases/                PostgreSQL, pool, repository pattern (sqlx)        (3 lesson)
14-web-development/          Axum: routing, CRUD, middleware, API test          (4 lesson)
15-advanced-rust/            macro, build script, Pin, unsafe, FFI, perf        (7 lesson)

exercises/                   latihan bertingkat + solusi (beginner→advanced)
projects/                    10 proyek: CLI, file, concurrency, async, TCP, REST, SQL
resources/                   cheatsheet, compiler errors, glossary, tautan resmi
src/                         library crate latihan + binary navigator (`lab`)
```

## Prasyarat

- Rust **stable** (edition 2024, minimum 1.85). Repo menyertakan
  `rust-toolchain.toml`, jadi `rustup` akan memilih toolchain yang benar.
- Git, terminal, dan editor dengan `rust-analyzer`.
- Opsional: Docker (untuk lesson database).

## Instalasi

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup component add clippy rustfmt
rustc --version && cargo --version
```

Detail langkah per OS: [`00-setup/installation.md`](00-setup/installation.md).

## Cara menjalankan lesson

Lesson **bukan** `main.rs` tunggal. Setiap lesson adalah contoh (example)
tersendiri:

```bash
cargo run --example hello1
cargo run --example variables1
cargo run --example tokio5
cargo run --example axum1          # server, berhenti sendiri setelah ~20 detik
cargo test --example axum4         # test API tanpa membuka port
```

Melihat daftar semua contoh:

```bash
cargo run --bin lab                # navigator: daftar fase dan contoh
cargo run --bin lab -- 11          # detail fase 11
```

Menjalankan proyek:

```bash
cargo run --bin word-counter -- README.md
cargo run --bin cli-calculator -- "2 + 3 * (4 - 1)"
cargo run --bin rest-api -- --port 8080 --detik 5
cargo run --bin postgres-crud -- list     # butuh DATABASE_URL
```

## Urutan belajar yang disarankan

1. **00 → 01** — pastikan `cargo run --example hello1` berhasil lebih dulu.
2. **02** — jangan lanjut sebelum aturan borrow "terasa" wajar. Ini fondasi
   semua fase berikutnya.
3. **03 → 04** — kumpulkan kosakata tipe dan pola.
4. **05** — biasakan `Result` dan `?`; hindari `unwrap()` pada input.
5. **06 → 07** — trait, generic, lifetime, lalu memecah kode ke modul.
6. **08** — tulis test untuk kode fase 03–06 milikmu sendiri.
7. **09 → 10** — pahami kapan butuh `Rc`/`RefCell`/`Mutex`, dan kapan tidak.
8. **11** — async butuh kesabaran; kerjakan `tokio1`…`tokio16` berurutan.
9. **12 → 14** — dari socket ke HTTP ke REST API.
10. **15** — macro, `Pin`, `unsafe`, FFI, performa.
11. **`projects/`** — kerjakan minimal proyek 1, 3, 8, dan 10.

## Checklist progres

- [ ] Fase 00 — rustc/cargo jalan, `cargo fmt --check` lolos
- [ ] Fase 01 — 10 lesson dijalankan
- [ ] Fase 02 — bisa menjelaskan move vs borrow vs slice tanpa melihat catatan
- [ ] Fase 03 — nyaman dengan `map`/`filter`/`collect`
- [ ] Fase 04 — bisa memodelkan data dengan enum + `match`
- [ ] Fase 05 — bisa membuat error type sendiri
- [ ] Fase 06 — bisa menulis generic + trait bound
- [ ] Fase 07 — bisa memecah crate menjadi modul
- [ ] Fase 08 — punya test untuk kode sendiri
- [ ] Fase 09 — tahu kapan `Rc<RefCell>` **tidak** diperlukan
- [ ] Fase 10 — bisa memakai `Arc<Mutex<T>>` dengan benar
- [ ] Fase 11 — paham `spawn`, `join!`, `select!`, dan `spawn_blocking`
- [ ] Fase 12 — bisa menulis client/server TCP dan HTTP
- [ ] Fase 13 — bisa memakai `sqlx` dengan parameter terikat
- [ ] Fase 14 — bisa menulis REST API + test-nya
- [ ] Fase 15 — bisa menulis macro dan `unsafe` dengan komentar `// SAFETY:`
- [ ] Proyek 1–10 — minimal 4 selesai dan diuji
- [ ] `exercises/` — semua latihan dikerjakan sebelum melihat solusi

## Perintah validasi (dipakai repo ini)

```bash
cargo fmt --check
cargo check --all-targets
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
```

## Troubleshooting

| Gejala | Penyebab & solusi |
| --- | --- |
| `cargo: command not found` | `source "$HOME/.cargo/env"` atau buka terminal baru |
| `linker 'cc' not found` | pasang build-essential (Linux) / Xcode CLT (macOS) |
| `error[E0658]: unstable feature` | kamu di nightly/versi salah; repo ini stable-only |
| `port already in use` | contoh server memakai port 3000–3003, 4000, 8080–8090; hentikan proses lama atau set `PORT` |
| `DATABASE_URL belum diset` | jalankan `docker compose -f 13-databases/docker-compose.yml up -d` lalu `export DATABASE_URL=postgres://lab:lab@localhost:5432/lab` |
| `json-api-client` gagal | proyek 4 butuh internet |
| build terasa lambat | ~114 target contoh; pakai `cargo check --example <nama>` saat iterasi |

## Konvensi repo

- Satu package, banyak target (`[[example]]`/`[[bin]]` didaftarkan eksplisit di
  `Cargo.toml` karena lesson berada di direktori fase, bukan `examples/`).
- Tidak ada `unsafe` kecuali di `15-advanced-rust/examples/unsafe1.rs` dan
  `ffi_layout1.rs`.
- Tidak ada `unwrap()`/`expect()` pada input yang bisa salah; `expect()` hanya
  untuk invariant yang benar-benar tidak mungkin gagal (mis. bind port demo).
- Contoh yang sengaja **tidak** bisa dikompilasi berada di
  `02-ownership-and-borrowing/compile-fail/` dan tidak didaftarkan sebagai target.
- Semua kode diformat dengan `cargo fmt` dan lolos `clippy -D warnings`.

## Website dokumentasi

Repo ini juga berisi situs dokumentasi untuk seluruh materi: halaman panduan,
satu halaman per lesson, latihan, proyek, dan referensi. Situsnya statis, dibangun
dengan [Astro](https://astro.build) dan [Fumadocs](https://fumadocs.dev), dan
memakai beberapa komponen antarmuka dari [beUI](https://beui.dev).

### Prasyarat

[Bun](https://bun.sh) 1.2 atau lebih baru. Kalau belum ada:

```bash
curl -fsSL https://bun.sh/install | bash
# atau: npm install -g bun
export PATH="$HOME/.bun/bin:$PATH"
bun --version
```

Rust hanya dibutuhkan untuk menjalankan lesson, bukan untuk membangun situsnya.

### Perintah

Semua perintah dijalankan dari root repository.

```bash
bun install          # pasang dependency situs (workspace: web/)
bun run dev          # server pengembangan di http://localhost:4321
bun run build        # bangun situs statis ke web/dist
bun run preview      # pratinjau hasil build
bun run check        # hasilkan ulang halaman docs lalu cek tipe TypeScript
bun run links:check  # periksa tautan internal (jalankan setelah build)
```

Untuk mengerjakan hal yang butuh server Rust, jalankan juga:

```bash
cargo run --bin lab -- 01        # daftar lesson fase 01
cargo run --example hello1
```

### Struktur situs

```text
web/
├── astro.config.mjs        Astro + integrasi Fumadocs
├── content/docs/           halaman dokumentasi (MDX)
│   ├── index.mdx           pengantar
│   ├── mulai/              setup, instalasi, program pertama
│   ├── jalur/              empat jalur belajar + pelacak progres
│   ├── fase/               dihasilkan dari lesson .rs (15 fase, 100 halaman)
│   ├── latihan/            dihasilkan dari exercises/
│   ├── proyek/             dihasilkan dari projects/
│   ├── referensi/          cheatsheet, compiler errors, glosarium
│   └── tentang/            konvensi, kontribusi, lisensi, peta migrasi
├── scripts/
│   ├── build-docs.mjs      generator halaman dari header //! lesson
│   ├── check-links.mjs     pemeriksa tautan internal
│   └── install-beui.py     vendor komponen beUI dari registry-nya
└── src/                    komponen landing, tema, dan integrasi MDX
```

Halaman di `fase/`, `latihan/`, `proyek/`, dan `referensi/` **dihasilkan** oleh
`bun run docs:build`. Jangan mengeditnya langsung: ubah berkas `.rs` atau
Markdown sumbernya, lalu jalankan ulang generator.

### Catatan

- Progres belajar disimpan di `localStorage` browser. Tidak ada akun dan tidak
  ada data yang dikirim ke server.
- Peta migrasi konten dari README dan materi lama ke halaman dokumentasi ada di
  `/docs/tentang/migrasi-konten`.
- Untuk pratinjau lewat proxy (bukan localhost), set
  `PREVIEW_ALLOWED_HOSTS=host-anda` saat menjalankan `bun run dev`.

## Lisensi

MIT OR Apache-2.0 (lihat metadata `Cargo.toml`).
