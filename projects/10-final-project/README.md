# Proyek 10 — TaskHub (proyek akhir)

**Tingkat:** Lanjutan · **Fase terkait:** 04, 05, 09, 11, 14
**Bin:** `taskhub` · **File:** [`src/main.rs`](src/main.rs)
**Butuh database:** tidak (persistensi JSON; lihat catatan di bawah).

## Masalah

TaskHub adalah REST API manajemen tugas yang **tetap menyimpan datanya** setelah
server dimatikan. Menggabungkan semua yang dipelajari: serde, Axum, state
bersama, error konsisten, filter, statistik, dan test tanpa port.

## Endpoint

| Method | Path | Keterangan |
| --- | --- | --- |
| GET | `/tugas?tag=&cari=&selesai=` | daftar dengan filter |
| GET | `/tugas/{id}` | satu tugas |
| POST | `/tugas` | buat (`{"judul":"...","tag":["rust"]}`) |
| PUT | `/tugas/{id}` | ubah status (`{"selesai":true}`) |
| DELETE | `/tugas/{id}` | hapus |
| GET | `/statistik` | total, selesai, belum, tag teratas |

## Contoh

```bash
cargo run -q --bin taskhub -- --file /tmp/taskhub.json --port 8090 --detik 5 &
curl -s -X POST localhost:8090/tugas -H 'content-type: application/json' \
     -d '{"judul":"selesai proyek","tag":["rust","api"]}'
curl -s "localhost:8090/tugas?tag=rust&cari=proyek"
curl -s localhost:8090/statistik
```

```text
{"id":1,"judul":"selesai proyek","tag":["rust","api"],"selesai":false}
{"total":1,"selesai":0,"belum":1,"tag":[["api",1],["rust",1]]}
```

## Kebutuhan teknis

1. `Gudang` memuat/menyimpan JSON; berkas tidak ada = mulai dari kosong (bukan
   error).
2. `RwLock<Gudang>` untuk baca-tulis; lock dilepas sebelum melakukan IO berat.
3. Filter `tag` (case-insensitive), `cari` (substring judul), dan `selesai`.
4. Statistik dengan tag terurut (jumlah menurun, lalu abjad).
5. Error JSON konsisten; detail internal hanya masuk log.
6. Simpan ulang saat shutdown (dan jelaskan mengapa menulis setiap request bisa
   mahal).
7. Test: filter, round-trip simpan/muat, dan alur HTTP dengan `oneshot`.

## Batasan yang perlu kamu ketahui

- Penulisan file dilakukan di dalam handler (`std::fs`), yang **memblokir**
  runtime async. Nama fungsi sebenarnya: gunakan `tokio::fs` atau
  `spawn_blocking`.
- Data ditulis utuh setiap kali; untuk data besar gunakan database (proyek 9).
- Tidak ada autentikasi. Jangan pernah mengekspos ini ke internet tanpa auth.

## Ekstensi

- Ganti `Gudang` JSON dengan `PgPool` + repository (proyek 9) tanpa mengubah
  bentuk API.
- Tambahkan `POST /tugas/{id}/tag` dan `DELETE /tugas/{id}/tag/{tag}`.
- Tambahkan `GET /statistik?dari=&sampai=` dengan waktu pembuatan tugas.
- Tambahkan halaman HTML sederhana yang memanggil API ini (fase 14).
