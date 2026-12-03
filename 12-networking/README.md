# Fase 12 — Networking

Semua aplikasi jaringan akhirnya memakai beberapa primitif yang sama: socket TCP
atau UDP, protokol di atasnya (HTTP), dan penanganan kegagalan (timeout, retry).

> **Prasyarat:** fase 11 (async & Tokio).

## Daftar lesson

| # | File | Example | Konsep utama |
| --- | --- | --- | --- |
| 1 | [`examples/tcp1.rs`](examples/tcp1.rs) | `tcp1` | TCP server + client, framing baris, `thread` |
| 2 | [`examples/udp1.rs`](examples/udp1.rs) | `udp1` | UDP datagram, tanpa koneksi, kehilangan paket |
| 3 | [`examples/http_client1.rs`](examples/http_client1.rs) | `http_client1` | HTTP request/response, status, header, JSON |
| 4 | [`examples/retry1.rs`](examples/retry1.rs) | `retry1` | timeout, retry dengan backoff, error jaringan |
| 5 | [`examples/http_server1.rs`](examples/http_server1.rs) | `http_server1` | server HTTP minimal dengan axum |

```bash
cargo run --example tcp1     # server + client di satu program (loopback)
cargo run --example udp1
cargo run --example http_client1
cargo run --example retry1
cargo run --example http_server1
```

Semua contoh berjalan di `127.0.0.1` (loopback) dan tidak memerlukan akses
internet, kecuali `http_client1` bila kamu mengubah URL-nya ke host publik.

## Konsep dasar yang perlu diingat

| Istilah | Arti praktis |
| --- | --- |
| Socket | ujung komunikasi, alamat + port |
| TCP | stream byte, andal, berurutan, harus di-framing sendiri |
| UDP | datagram, cepat, bisa hilang/duplikat, tanpa urutan |
| Port | angka 0-65535; 0 = minta OS memilihkan |
| DNS | menerjemahkan nama ke alamat IP (dilakukan library) |
| TLS | enkripsi; di Rust biasanya lewat `rustls` (dipakai `reqwest`) |
| Timeout | wajib untuk setiap operasi jaringan |

## Checklist progres

- [ ] `tcp1` — bisa menjelaskan kenapa TCP butuh framing
- [ ] `udp1` — bisa menjelaskan kapan UDP lebih tepat dari TCP
- [ ] `http_client1` — bisa membaca status, header, dan body JSON
- [ ] `retry1` — bisa membedakan error yang layak di-retry dan yang tidak
- [ ] `http_server1` — bisa menjalankan server lokal dan mengujinya dengan `curl`

## Latihan

- `exercises/intermediate/ex_net.rs` — client TCP dengan timeout dan retry

Lanjut: [`../13-databases/README.md`](../13-databases/README.md)
