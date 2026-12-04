/**
 * Landing page content that comes from the repository itself.
 *
 * Anything numeric here is read from `lab-data.ts`, which reads the Rust
 * sources at build time. Nothing in this file is estimated.
 */
import type { Phase } from './lab-data';
import { docsRoute } from './shared';

export interface LandingPath {
  id: string;
  name: string;
  who: string;
  outcome: string;
  /** Phase indices, zero-based, inclusive. Drives the phase map highlight. */
  range: { from: number; to: number };
  /** Extra text after the phase range, for paths that end in projects. */
  tail?: string;
  href: string;
}

export const paths: LandingPath[] = [
  {
    id: 'pemula',
    name: 'Baru mulai',
    who: 'Belum pernah menulis Rust, atau baru memasang rustup.',
    outcome:
      'Bisa menjalankan contoh, membaca pesan compiler, dan menjelaskan kenapa variabel bersifat immutable.',
    range: { from: 0, to: 2 },
    href: `${docsRoute}/jalur/pemula`,
  },
  {
    id: 'fundamental',
    name: 'Fondasi Rust',
    who: 'Sudah bisa menulis fungsi dan loop, ingin aturan tipe serta ownership-nya jelas.',
    outcome: 'Nyaman dengan enum, pattern matching, Result, dan menulis error type sendiri.',
    range: { from: 1, to: 5 },
    href: `${docsRoute}/jalur/fundamental`,
  },
  {
    id: 'menengah',
    name: 'Menengah',
    who: 'Sudah paham ownership dan ingin kode yang bisa dipakai ulang serta berjalan bersamaan.',
    outcome:
      'Bisa menulis generic dengan trait bound, memilih iterator, dan memakai tokio tanpa menebak.',
    range: { from: 6, to: 12 },
    href: `${docsRoute}/jalur/menengah`,
  },
  {
    id: 'praktik',
    name: 'Praktik',
    who: 'Ingin membangun layanan nyata: REST API, database, dan pekerjaan paralel.',
    outcome: 'Punya API berjalan dengan test, koneksi PostgreSQL, dan satu proyek akhir yang utuh.',
    range: { from: 13, to: 15 },
    tail: 'lalu projects/',
    href: `${docsRoute}/jalur/praktik`,
  },
];

/** `Fase 00–02`, computed from the range so the label cannot drift. */
export function rangeLabel(path: LandingPath): string {
  const pad = (value: number) => String(value).padStart(2, '0');
  const from = pad(path.range.from);
  const to = pad(path.range.to);
  const range = from === to ? `Fase ${from}` : `Fase ${from}–${to}`;
  return path.tail ? `${range}, ${path.tail}` : range;
}

export interface LessonStep {
  n: string;
  title: string;
  body: string;
  cmd: string;
}

/** The four steps of one lesson, exactly as the docs describe them. */
export const lessonSteps: LessonStep[] = [
  {
    n: '01',
    title: 'Jalankan contohnya',
    body: 'Baca output yang sebenarnya sebelum membaca penjelasan.',
    cmd: 'cargo run --example variables1',
  },
  {
    n: '02',
    title: 'Baca penjelasan dan bagian eksperimen',
    body: 'Setiap lesson menutup dengan kesalahan umum yang sering terjadi.',
    cmd: 'cargo doc --no-deps --open',
  },
  {
    n: '03',
    title: 'Rusak dengan sengaja',
    body: 'Hapus mut, ubah tipe, pindahkan nilai. Compiler mengajari lebih cepat dari artikel.',
    cmd: 'cargo check --example variables1',
  },
  {
    n: '04',
    title: 'Kerjakan latihan, baru bandingkan solusi',
    body: 'Latihan bisa dikompilasi sejak awal dan menandai bagian TODO.',
    cmd: 'cargo run --example ex_basics',
  },
];

/** The four commands the repository uses to keep itself honest. */
export const validationCommands = [
  'cargo fmt --check',
  'cargo check --all-targets',
  'cargo clippy --all-targets --all-features -- -D warnings',
  'cargo test --all-targets',
];

/** Cargo binary for each project, read from `[[bin]]` in Cargo.toml. */
export function projectCommand(bin: string): string {
  return `cargo run --bin ${bin}`;
}

export interface LessonRef {
  /** `/docs/fase/<phase>/<example>` */
  url: string;
  /** `01.02` */
  number: string;
  title: string;
  /** `Lesson 01.02 · Variables` — used on the continue button and its label. */
  label: string;
}

/**
 * Every lesson in reading order. Serialised into the page so the browser can
 * work out "what comes after the last lesson I finished" without a request.
 */
export function serialiseLessons(phases: Phase[]): LessonRef[] {
  return phases.flatMap((phase) =>
    phase.lessons.map((lesson) => ({
      url: `${docsRoute}/fase/${phase.slug}/${lesson.name}`,
      number: lesson.number,
      title: lesson.title,
      label: lesson.number ? `Lesson ${lesson.number} · ${lesson.title}` : lesson.title,
    })),
  );
}
