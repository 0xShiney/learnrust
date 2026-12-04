import { BouncyAccordion } from '@/components/motion/bouncy-accordion';

const items = [
  {
    id: 'nightly',
    title: 'Apakah butuh Rust nightly?',
    description:
      'Tidak. Seluruh repo memakai Rust stable dengan edition 2024, jadi butuh rustc 1.85 atau lebih baru. Ada rust-toolchain.toml yang memilih toolchain-nya otomatis lewat rustup.',
  },
  {
    id: 'pengalaman',
    title: 'Saya belum pernah menulis Rust sama sekali, mulai dari mana?',
    description:
      'Fase 00 lalu fase 01. Di fase 00 kamu memasang rustup, membuka editor, dan menjalankan cargo run --example hello1. Fase 02 tentang ownership sebaiknya dikerjakan pelan-pelan karena hampir semua error berikutnya berasal dari sana.',
  },
  {
    id: 'docker',
    title: 'Apakah semua materi bisa dijalankan tanpa Docker?',
    description:
      'Hampir semua. Hanya fase 13 tentang PostgreSQL yang membutuhkan database. Folder 13-databases berisi docker-compose.yml, dan contohnya keluar dengan pesan jelas kalau DATABASE_URL belum diset.',
  },
  {
    id: 'bahasa',
    title: 'Kenapa penjelasannya bahasa Indonesia tapi kodenya bahasa Inggris?',
    description:
      'Penjelasan dan komentar memakai bahasa Indonesia supaya konsepnya cepat masuk. Nama tipe, fungsi, dan kata kunci tetap bahasa Inggris supaya kamu terbiasa membaca dokumentasi resmi dan pesan compiler.',
  },
  {
    id: 'validasi',
    title: 'Bagaimana materi ini dijaga tetap benar?',
    description:
      'Setiap contoh adalah target Cargo yang didaftarkan eksplisit, lalu diperiksa dengan cargo fmt --check, cargo check --all-targets, cargo clippy -D warnings, dan cargo test --all-targets. Output yang ditulis di dokumentasi diambil dari hasil menjalankan contohnya.',
  },
  {
    id: 'kontribusi',
    title: 'Boleh menambah lesson atau memperbaiki penjelasan?',
    description:
      'Boleh. Satu lesson adalah satu file di dalam folder fase, didaftarkan di Cargo.toml, dengan header metadata dan bagian penjelasan, output, eksperimen, latihan, serta kesalahan umum. Setelah menambah file, jalankan perintah validasi di README.',
  },
];

export function Faq() {
  return <BouncyAccordion items={items} defaultValue="nightly" collapsible />;
}
