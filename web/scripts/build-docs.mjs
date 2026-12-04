#!/usr/bin/env bun
/**
 * Turn the Rust lab into documentation pages.
 *
 * Lessons live as `//!` doc comments on top of real, compiled examples. Instead
 * of retyping them into MDX (where they would drift), this script reads the
 * source files, splits the documented sections, and writes one MDX page per
 * lesson with the code and the documented output attached.
 *
 * Run with: bun run docs:build   (from web/)
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const WEB = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const ROOT = resolve(WEB, '..');
const OUT = join(WEB, 'content', 'docs');

const PHASE_DIR = /^\d{2}-[a-z-]+$/;

// ---------------------------------------------------------------- utilities

const read = (path) => readFileSync(join(ROOT, path), 'utf8');
const rel = (path) => join(ROOT, path);
const exists = (path) => existsSync(rel(path));

function write(path, content) {
  const target = join(OUT, path);
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, content.endsWith('\n') ? content : `${content}\n`, 'utf8');
}

/** Quote a value for YAML frontmatter. Titles are plain text: no backticks. */
function yaml(value) {
  return `'${String(value)
    .replace(/`/g, '')
    .replace(/'/g, "''")
    .replace(/\n+/g, ' ')
    .trim()}'`;
}

/** Escape only what MDX would otherwise read as JSX, leaving code spans alone. */
function mdxSafe(markdown) {
  let fence = false;
  return markdown
    .split('\n')
    .map((line) => {
      if (/^\s*(```|~~~)/.test(line)) {
        fence = !fence;
        return line;
      }
      if (fence) return line;

      // MDX has no autolinks, so <https://rustup.rs> becomes [url](url).
      const protectedLine = line.replace(/<((?:https?|mailto):[^>\s]+)>/gi, '[$1]($1)');

      let inCode = false;
      let out = '';
      for (const char of protectedLine) {
        if (char === '`') inCode = !inCode;
        if (!inCode && (char === '<' || char === '{' || char === '}')) {
          out += char === '<' ? '&lt;' : char === '{' ? '&#123;' : '&#125;';
        } else {
          out += char;
        }
      }
      return out;
    })
    .join('\n');
}

function frontmatter(fields) {
  const lines = Object.entries(fields)
    .filter(([, value]) => value !== undefined && value !== null && value !== '')
    .map(([key, value]) => `${key}: ${yaml(value)}`);
  return `---\n${lines.join('\n')}\n---\n`;
}

function fence(lang, body, title) {
  const meta = title ? ` title="${title}"` : '';
  return `\`\`\`${lang}${meta}\n${body.replace(/\n+$/, '')}\n\`\`\``;
}

/** Collapse hard-wrapped prose into paragraphs; leave code, lists and JSX alone. */
const BLOCK_START = /^(\s|#|\||-|\d+\.|>|`|~|<)/;

function unwrapWrapped(markdown) {
  const lines = markdown.split('\n');
  const out = [];
  let fence = false;

  for (let index = 0; index < lines.length; index += 1) {
    let line = lines[index];

    if (/^\s*(```|~~~)/.test(line)) {
      fence = !fence;
      out.push(line);
      continue;
    }
    if (fence || !line.trim() || BLOCK_START.test(line)) {
      out.push(line);
      continue;
    }

    while (index + 1 < lines.length) {
      const next = lines[index + 1];
      if (!next.trim() || BLOCK_START.test(next)) break;
      index += 1;
      line += ` ${next.trim()}`;
    }
    out.push(line);
  }

  return out.join('\n');
}

// ------------------------------------------------------------- lesson parse

const docLines = (source) =>
  source
    .split('\n')
    .filter((line) => line.startsWith('//!'))
    .map((line) => line.slice(3).replace(/^ /, ''));

const codeLines = (source) =>
  source
    .split('\n')
    .filter((line) => !line.startsWith('//!'))
    .join('\n')
    .trim();

/** `**Key:** value`, including the wrapped continuation lines of the value. */
/**
 * Read the `**Key:** value` pairs of a lesson header. Several pairs share one
 * line, separated by `·`, and a value can wrap onto the following line.
 */
function metadata(doc) {
  const meta = {};
  let lastKey = null;
  for (const line of doc) {
    if (line.startsWith('## ')) break;
    let matched = false;
    for (const segment of line.split('·')) {
      const match = segment.match(/^\s*\*\*([^*]+):\*\*\s*(.*)$/);
      if (!match) continue;
      lastKey = match[1].trim();
      meta[lastKey] = match[2].trim();
      matched = true;
    }
    if (!matched && lastKey && line.trim() && !line.startsWith('#')) {
      meta[lastKey] = `${meta[lastKey]} ${line.trim()}`.trim();
    }
    if (!line.trim()) lastKey = null;
  }
  return meta;
}

function sections(doc) {
  const found = {};
  let name = null;
  for (const line of doc) {
    const heading = line.match(/^##\s+(.+)$/);
    if (heading) {
      name = heading[1].trim();
      found[name] = [];
      continue;
    }
    if (name) found[name].push(line);
  }
  return Object.fromEntries(
    Object.entries(found).map(([key, value]) => [key, value.join('\n').trim()]),
  );
}

const stripFence = (text) =>
  text
    .replace(/^\s*```[a-z]*\s*\n/, '')
    .replace(/\n\s*```\s*$/, '')
    .trim();

function lessonFiles(phase) {
  const dir = join(ROOT, phase, 'examples');
  if (!existsSync(dir)) return [];
  const files = [];
  for (const entry of readdirSync(dir, { withFileTypes: true }).sort((a, b) =>
    a.name.localeCompare(b.name),
  )) {
    if (entry.isFile() && entry.name.endsWith('.rs')) {
      files.push(join(phase, 'examples', entry.name));
    } else if (entry.isDirectory() && existsSync(join(dir, entry.name, 'main.rs'))) {
      files.push(join(phase, 'examples', entry.name, 'main.rs'));
    }
  }
  return files;
}

function parseLesson(file, phase) {
  const source = read(file);
  const doc = docLines(source);
  const meta = metadata(doc);
  const body = sections(doc);
  const heading = doc.find((line) => line.startsWith('# ')) ?? '';
  const headingMatch = heading.match(/^#\s*Lesson\s+([\d.]+)\s*[—-]\s*(.+)$/);
  const name = file.includes('/examples/')
    ? file.split('/examples/')[1].replace(/\/main\.rs$/, '').replace(/\.rs$/, '')
    : file;

  return {
    name,
    file,
    normFile: file.split('\\').join('/'),
    number: headingMatch?.[1] ?? '',
    title: headingMatch?.[2]?.trim() ?? name,
    meta,
    sections: body,
    code: codeLines(source),
    phase,
  };
}

function parsePhase(slug) {
  const readmePath = join(slug, 'README.md');
  const readme = exists(readmePath) ? read(readmePath) : '';
  const lines = readme.split('\n');
  const title = (lines.find((line) => line.startsWith('# ')) ?? '').replace(/^#\s*/, '');
  const summaryLines = [];
  let started = false;
  for (const line of lines.slice(1)) {
    if (!line.trim()) {
      if (started) break;
      continue;
    }
    if (line.startsWith('>') || line.startsWith('#')) {
      if (started) break;
      continue;
    }
    started = true;
    summaryLines.push(line.trim());
  }

  // A README checklist has one entry per runnable lesson, so it doubles as the
  // "what you can do after this" list.
  const checklist = [];
  const checklistAt = lines.findIndex((line) => line.startsWith('## Checklist progres'));
  if (checklistAt >= 0) {
    for (const line of lines.slice(checklistAt + 1)) {
      if (line.startsWith('## ')) break;
      const item = line.match(/^- \[ \] (.+)$/);
      if (item) checklist.push(item[1].trim());
    }
  }

  const lessons = lessonFiles(slug)
    .map((file) => parseLesson(file, slug))
    .sort((a, b) => a.number.localeCompare(b.number, 'en', { numeric: true }));

  return {
    slug,
    number: slug.slice(0, 2),
    title: title.replace(/^Fase\s+\d+\s*[—-]\s*/, ''),
    summary: summaryLines.join(' '),
    checklist,
    lessons,
  };
}

function lessonPage(lesson, phase) {
  const run = (lesson.meta.Jalankan ?? '').replace(/`/g, '');
  const level = lesson.meta.Difficulty ?? lesson.meta.Tingkat ?? '';
  const concepts = lesson.meta.Konsep ?? '';
  const prereq = lesson.meta.Prasyarat ?? '';
  const outcome = lesson.meta['Hasil belajar'] ?? '';
  const slug = `/docs/fase/${phase.slug}/${lesson.name}`;

  const parts = [
    frontmatter({
      title: `${lesson.number} · ${lesson.title}`,
      description: concepts || outcome || lesson.title,
      icon: undefined,
    }),
    [
      level && `\`${level}\``,
      prereq && `prasyarat ${prereq}`,
      run && `\`${run}\``,
    ]
      .filter(Boolean)
      .join(' · '),
    '',
    outcome ? `<LabCallout tone="tujuan">\n${mdxSafe(unwrapWrapped(outcome))}\n</LabCallout>` : '',
    '',
    '## Konsep',
    '',
    mdxSafe(unwrapWrapped(lesson.sections.Penjelasan ?? '')),
    '',
    '## Kode lengkap',
    '',
    run ? `Dijalankan dengan \`${run}\`.` : '',
    '',
    fence('rust', lesson.code, lesson.normFile),
    '',
    lesson.sections['Output yang diharapkan']
      ? ['## Output yang diharapkan', '', fence('text', stripFence(lesson.sections['Output yang diharapkan']))].join('\n')
      : '',
    '',
    lesson.sections.Eksperimen ? ['## Eksperimen', '', mdxSafe(unwrapWrapped(lesson.sections.Eksperimen))].join('\n') : '',
    '',
    lesson.sections.Latihan ? ['## Latihan', '', mdxSafe(unwrapWrapped(lesson.sections.Latihan))].join('\n') : '',
    '',
    lesson.sections['Kesalahan umum']
      ? ['## Kesalahan umum', '', mdxSafe(unwrapWrapped(lesson.sections['Kesalahan umum']))].join('\n')
      : '',
    '',
    `<LessonProgress slug="${slug}" title=${JSON.stringify(`${lesson.number} · ${lesson.title}`)} />`,
  ];

  return parts.join('\n').replace(/\n{3,}/g, '\n\n');
}

function phaseIndex(phase) {
  const rows = phase.lessons
    .map(
      (lesson) =>
        `| ${lesson.number} | [${lesson.title}](/docs/fase/${phase.slug}/${lesson.name}) | ${(lesson.meta.Konsep ?? '').replace(/\|/g, '\\|')} |`,
    )
    .join('\n');

  const checklist = phase.checklist.length
    ? ['## Yang bisa kamu lakukan setelah fase ini', '', ...phase.checklist.map((item) => `- ${item}`)].join('\n')
    : '';

  return [
    frontmatter({
      title: `Fase ${phase.number}: ${phase.title}`,
      description: phase.summary,
    }),
    mdxSafe(unwrapWrapped(phase.summary)),
    '',
    phase.lessons.length
      ? ['## Lesson', '', '| # | Lesson | Konsep |', '| --- | --- | --- |', rows].join('\n')
      : '',
    '',
    checklist,
    '',
    `Ingin melihat semua fase sekaligus? Buka [daftar fase](/docs/fase).`,
  ]
    .join('\n')
    .replace(/\n{3,}/g, '\n\n');
}

// ------------------------------------------------------------ other sources

/** Rewrite relative Markdown links so they survive outside the repository tree. */
function rewriteLinks(markdown, path) {
  const dir = dirname(path);
  return markdown.replace(/\]\((?!https?:|#|\/)([^)]+)\)/g, (match, href) => {
    const clean = href.replace(/^\.\//, '');
    return `](https://github.com/0xShiney/learnrust/blob/main/${join(dir, clean).split('\\').join('/')})`;
  });
}

function markdownPage({ title, description, markdown, path }) {
  const heading = markdown.match(/^#\s+(.+)$/m);
  return [
    frontmatter({
      title: title ?? heading?.[1] ?? 'Dokumentasi',
      description,
    }),
    mdxSafe(unwrapWrapped(rewriteLinks(markdown.replace(/^#\s+.+\n/, ''), path).trim())),
  ].join('\n');
}

// ------------------------------------------------------------------ output

// Only the fully generated folders are rebuilt from scratch; the hand-written
// guide pages (index, jalur, tentang, mulai) live beside them.
for (const folder of ['fase', 'latihan', 'proyek', 'referensi']) {
  rmSync(join(OUT, folder), { recursive: true, force: true });
}
mkdirSync(OUT, { recursive: true });

const phases = readdirSync(ROOT)
  .filter((entry) => PHASE_DIR.test(entry) && statSync(rel(entry)).isDirectory())
  .sort();

const taught = phases.filter((phase) => phase !== '00-setup').map(parsePhase);

// Phase pages
write(
  'fase/meta.json',
  JSON.stringify({ title: 'Fase', pages: ['index', ...taught.map((phase) => phase.slug)] }, null, 2),
);
for (const phase of taught) {
  write(`fase/${phase.slug}/index.mdx`, phaseIndex(phase));
  write(
    `fase/${phase.slug}/meta.json`,
    JSON.stringify(
      { title: `Fase ${phase.number}`, pages: ['index', ...phase.lessons.map((lesson) => lesson.name)] },
      null,
      2,
    ),
  );
  for (const lesson of phase.lessons) {
    write(`fase/${phase.slug}/${lesson.name}.mdx`, lessonPage(lesson, phase));
  }
}

// Setup guides come straight from 00-setup: they are already prose.
const setup = [
  ['installation.md', 'instalasi', 'Instalasi Rust'],
  ['commands.md', 'perintah-cargo', 'Perintah cargo sehari-hari'],
  ['cargo-anatomy.md', 'anatomi-proyek', 'Anatomi proyek Cargo'],
];
for (const [file, slug, title] of setup) {
  if (!exists(`00-setup/${file}`)) continue;
  write(
    `mulai/${slug}.mdx`,
    markdownPage({ title, markdown: read(`00-setup/${file}`), path: `00-setup/${file}` }),
  );
}

// Exercises
const exerciseDir = join(ROOT, 'exercises');
const exercises = [];
if (existsSync(exerciseDir)) {
  for (const level of readdirSync(exerciseDir, { withFileTypes: true })) {
    if (!level.isDirectory()) continue;
    for (const entry of readdirSync(join(exerciseDir, level.name), { withFileTypes: true })) {
      if (!entry.isFile() || !entry.name.endsWith('.rs')) continue;
      const file = `exercises/${level.name}/${entry.name}`;
      const doc = docLines(read(file));
      const title = (doc.find((line) => line.startsWith('# ')) ?? '').replace(/^#\s*/, '');
      const meta = metadata(doc);
      const solutionPath = `exercises/${level.name}/solutions/${entry.name}`;
      const slug = entry.name.replace(/^ex_/, '').replace(/\.rs$/, '');
      const name = entry.name.replace(/\.rs$/, '');
      const tasks = sections(doc).Tugas ?? '';
      const run = (meta.Jalankan ?? '').replace(/`/g, '');

      const body = [
        frontmatter({
          title: title.replace(/^Latihan\s+/, ''),
          description: `${meta.Tingkat ?? level.name} · ${meta.Prasyarat ?? ''}`.replace(/\s*·\s*$/, ''),
        }),
        `\`${meta.Tingkat ?? level.name}\`${meta.Prasyarat ? ` · prasyarat ${meta.Prasyarat}` : ''}`,
        '',
        run ? `Jalankan versi latihannya dengan \`${run}\`.` : '',
        '',
        '## Tugas',
        '',
        mdxSafe(unwrapWrapped(tasks)),
        '',
        '## Berkas latihan',
        '',
        fence('rust', codeLines(read(file)), file),
        '',
        exists(solutionPath) ? '<details>\n<summary>Lihat solusi</summary>\n' : '',
        '',
        exists(solutionPath) ? fence('rust', codeLines(read(solutionPath)), solutionPath) : '',
        '',
        exists(solutionPath)
          ? `\n\`\`\`bash\ncargo run --example sol_${name}\n\`\`\`\n</details>`
          : '',
      ]
        .join('\n')
        .replace(/\n{3,}/g, '\n\n');

      write(`latihan/${slug}.mdx`, body);
      exercises.push({ slug, title, level: level.name, file });
    }
  }
}
write(
  'latihan/meta.json',
  JSON.stringify({ title: 'Latihan', pages: ['index', ...exercises.map((item) => item.slug)] }, null, 2),
);

// Projects
const projectsDir = join(ROOT, 'projects');
const projects = [];
if (existsSync(projectsDir)) {
  for (const entry of readdirSync(projectsDir, { withFileTypes: true })) {
    if (!entry.isDirectory() || !/^\d{2}-/.test(entry.name)) continue;
    const readmePath = `projects/${entry.name}/README.md`;
    const sourcePath = `projects/${entry.name}/src/main.rs`;
    const readme = read(readmePath);
    const title = (readme.match(/^#\s+(.+)$/m)?.[1] ?? entry.name).replace(/^Proyek\s+\d+\s*[—-]\s*/, '');
    const body = [
      frontmatter({
        title,
        description: readme.match(/\*\*Tingkat:\*\*\s*([^·\n]+)/)?.[1]?.trim() ?? '',
      }),
      mdxSafe(unwrapWrapped(rewriteLinks(readme.replace(/^#\s+.+\n/, '').trim(), readmePath))),
      '',
      '## Kode',
      '',
      fence('rust', codeLines(read(sourcePath)), sourcePath),
    ].join('\n');
    write(`proyek/${entry.name}.mdx`, body);
    projects.push({ slug: entry.name, title });
  }
}
write(
  'proyek/meta.json',
  JSON.stringify({ title: 'Proyek', pages: ['index', ...projects.map((item) => item.slug)] }, null, 2),
);

// Reference material
const reference = [
  ['cheatsheet', 'rust-cheatsheet.md', 'Cheatsheet Rust'],
  ['compiler-errors', 'compiler-errors.md', 'Membaca pesan compiler'],
  ['glossary', 'glossary.md', 'Glosarium'],
  ['tautan', 'README.md', 'Tautan belajar'],
];
for (const [slug, file, title] of reference) {
  if (!exists(`resources/${file}`)) continue;
  write(
    `referensi/${slug}.mdx`,
    markdownPage({ title, markdown: read(`resources/${file}`), path: `resources/${file}` }),
  );
}
write(
  'referensi/meta.json',
  JSON.stringify({ title: 'Referensi', pages: ['index', ...reference.map(([slug]) => slug)] }, null, 2),
);

// Section indexes
write(
  'fase/index.mdx',
  [
    frontmatter({
      title: 'Fase belajar',
      description: 'Enam belas fase berurutan, dari instalasi sampai macro dan unsafe.',
    }),
    'Materi disusun berurutan. Setiap fase berisi lesson yang bisa dijalankan sendiri dengan `cargo run --example <nama>`.',
    '',
    '| Fase | Topik | Lesson |',
    '| --- | --- | --- |',
    ...taught.map(
      (phase) =>
        `| [${phase.number}](/docs/fase/${phase.slug}) | ${phase.title} | ${phase.lessons.length} |`,
    ),
    '',
    'Fase 00 tidak berisi lesson: isinya panduan instalasi dan perintah `cargo`, dan kamu bisa membacanya di [Mulai](/docs/mulai).',
  ].join('\n'),
);

write(
  'latihan/index.mdx',
  [
    frontmatter({
      title: 'Latihan',
      description: 'Tujuh latihan bertingkat dengan solusi terpisah.',
    }),
    'Kerjakan sendiri dulu, baru buka solusinya. Setiap berkas latihan sudah bisa dikompilasi dan menandai bagian yang perlu kamu isi dengan `TODO`.',
    '',
    fence('bash', '# jalankan versi latihan\ncargo run --example ex_basics\n\n# bandingkan dengan solusi setelah selesai\ncargo run --example sol_ex_basics'),
    '',
    '| Tingkat | Latihan | Berkas |',
    '| --- | --- | --- |',
    ...exercises.map(
      (item) =>
        `| ${item.level} | [${item.title.replace(/^Latihan\s+/, '')}](/docs/latihan/${item.slug}) | \`${item.file}\` |`,
    ),
    '',
    '## Aturan main',
    '',
    '1. Tulis solusi tanpa `unwrap()` pada input yang bisa salah.',
    '2. Tambahkan test kecil di dalam berkas solusimu dengan `#[cfg(test)]`.',
    '3. Jalankan `cargo fmt` dan `cargo clippy --all-targets` setelah selesai.',
    '4. Kalau solusimu berbeda tetapi sama-sama benar, catat trade-off-nya.',
  ].join('\n'),
);

write(
  'proyek/index.mdx',
  [
    frontmatter({
      title: 'Proyek',
      description: 'Sepuluh proyek dengan kebutuhan tertulis dan langkah pengerjaan.',
    }),
    'Setiap proyek adalah binary Cargo sendiri, jadi bisa dijalankan dengan `cargo run --bin <nama>`. Kerjakan minimal proyek 1, 3, 8, dan 10 kalau kamu mengikuti jalur praktik.',
    '',
    '| # | Proyek | Bin |',
    '| --- | --- | --- |',
    ...projects.map(
      (item) =>
        `| ${item.slug.slice(0, 2)} | [${item.title}](/docs/proyek/${item.slug}) | \`${item.slug.replace(/^\d+-/, '')}\` |`,
    ),
    '',
    'Nama `bin` yang sebenarnya tercantum di halaman masing-masing proyek; beberapa di antaranya berbeda dari nama folder.',
  ].join('\n'),
);

write(
  'referensi/index.mdx',
  [
    frontmatter({
      title: 'Referensi',
      description: 'Cheatsheet, pesan compiler, dan glosarium istilah Rust.',
    }),
    'Tiga halaman rujukan yang dipakai berulang kali saat mengerjakan fase-fase akhir.',
    '',
    '<Cards>',
    '  <Card title="Cheatsheet Rust" href="/docs/referensi/cheatsheet">Sintaks dan API yang paling sering dicari.</Card>',
    '  <Card title="Membaca pesan compiler" href="/docs/referensi/compiler-errors">Kode error yang sering muncul dan cara memperbaikinya.</Card>',
    '  <Card title="Glosarium" href="/docs/referensi/glossary">Istilah Rust dan sistem, dijelaskan singkat.</Card>',
    '  <Card title="Tautan belajar" href="/docs/referensi/tautan">Dokumentasi resmi, crate yang dipakai repo, dan alat tambahan.</Card>',
    '</Cards>',
  ].join('\n'),
);

const counts = {
  phases: taught.length,
  lessons: taught.reduce((sum, phase) => sum + phase.lessons.length, 0),
  exercises: exercises.length,
  projects: projects.length,
};
console.log(
  `docs: ${counts.phases} fase, ${counts.lessons} lesson, ${counts.exercises} latihan, ${counts.projects} proyek`,
);
