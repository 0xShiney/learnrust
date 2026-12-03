# Proyek 7 — TCP Chat Server

**Tingkat:** Lanjutan · **Fase terkait:** 11, 12, 10
**Bin:** `tcp-chat-server` · **File:** [`src/main.rs`](src/main.rs)

## Masalah

Server chat TCP: banyak klien terhubung sekaligus, setiap pesan disiarkan ke
semua klien. Menunjukkan `TcpListener`, `tokio::spawn` per koneksi,
`broadcast::channel`, dan `select!`.

## Kebutuhan

1. Terima koneksi tanpa henti; satu task per klien (`tokio::spawn`).
2. Siarkan pesan ke semua klien (`broadcast::Sender`), termasuk pengirimnya.
3. Tangani `RecvError::Lagged` (klien lambat) tanpa memutus koneksi.
4. Tangani klien yang memutus koneksi tanpa panic.
5. Mode `--demo`: jalankan dua klien uji pada port acak, cetak transkrip, keluar
   sendiri (berguna untuk verifikasi otomatis).
6. `--port` dan `--batas-demo` dari `clap`; `Ctrl+C` menghentikan server biasa.

## Contoh keluaran (mode demo)

```text
$ cargo run -q --bin tcp-chat-server -- --demo
server mendengarkan di 127.0.0.1:53421
uji cepat: nc 127.0.0.1 53421
klien-1 terhubung
klien-A mengirim : halo dari A
klien-A menerima: klien-1: halo dari A
klien-2 terhubung
klien-B mengirim : halo dari B
klien-B menerima: klien-2: halo dari B
demo selesai
```

Urutan baris bisa sedikit berbeda karena kedua klien berjalan bersamaan.

## Langkah pengerjaan

1. Server echo satu klien (lihat `12-networking/examples/tcp1.rs`).
2. Tambahkan `broadcast::channel` dan siarkan pesan.
3. Pisahkan `baca`/`tulis` dengan `into_split` agar bisa membaca dan menulis
   bersamaan.
4. Tambahkan `select!` untuk dua sumber: input klien dan siaran.
5. Tambahkan mode demo agar bisa diuji tanpa terminal interaktif.

## Ekstensi

- Nama pengguna: baris pertama klien dianggap nickname.
- Riwayat pesan terakhir (mis. 50) dikirim ke klien baru.
- Room terpisah (`/join nama-room`) memakai `HashMap<String, Sender>`.
- Ganti protokol baris dengan JSON (`{"user":..., "pesan":...}`) memakai serde.
