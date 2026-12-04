/**
 * Build-time view of the lab itself.
 *
 * The landing page must never claim a number the repository does not have, so
 * everything here is read from the Rust sources while Astro builds.
 */
import { readdirSync, readFileSync, statSync, existsSync } from 'node:fs';
import { join, resolve } from 'node:path';

/**
 * Repository root. Astro runs with `web/` as the working directory, and bundling
 * rewrites `import.meta.url`, so the parent of the cwd is the stable answer.
 */
export const repoRoot = existsSync(resolve(process.cwd(), '..', 'Cargo.toml'))
  ? resolve(process.cwd(), '..')
  : resolve(process.cwd(), '..', '..');

export interface Lesson {
  /** Example target name, e.g. `variables1`. */
  name: string;
  /** `01.02` */
  number: string;
  title: string;
  /** Relative path from the repository root. */
  file: string;
  difficulty: string;
  concepts: string;
}

export interface Phase {
  /** `01-fundamentals` */
  slug: string;
  number: string;
  title: string;
  summary: string;
  lessons: Lesson[];
  /** Lessons that are directories (module demos) have their own main.rs. */
  isGuide: boolean;
}

const PHASE_DIR = /^\d{2}-[a-z-]+$/;

function read(path: string): string {
  return readFileSync(join(repoRoot, path), 'utf8');
}

function lines(path: string): string[] {
  return read(path).split('\n');
}

/** Every `//!` line of a lesson, without the marker. */
function docBlock(source: string): string[] {
  return source
    .split('\n')
    .filter((line) => line.startsWith('//!'))
    .map((line) => line.slice(3).replace(/^ /, ''));
}

function field(doc: string[], name: string): string {
  const line = doc.find((entry) => entry.includes(`**${name}:**`));
  if (!line) return '';
  return line.replace(/^.*\*\*[^:]+\*\*:?\s*/, '').replace(/·.*$/, '').trim();
}

function firstLessonFile(dir: string): string | null {
  const examples = join(repoRoot, dir, 'examples');
  if (!existsSync(examples)) return null;
  for (const entry of readdirSync(examples, { withFileTypes: true })) {
    if (entry.isFile() && entry.name.endsWith('.rs')) return join('examples', entry.name);
    if (entry.isDirectory() && existsSync(join(examples, entry.name, 'main.rs'))) {
      return join('examples', entry.name, 'main.rs');
    }
  }
  return null;
}

function parseLesson(file: string, phase: string): Lesson {
  const doc = docBlock(read(file));
  const heading = doc.find((line) => line.startsWith('# ')) ?? '';
  const match = heading.match(/#\s*Lesson\s+([\d.]+)\s*[—-]\s*(.+)/);
  return {
    name: file.includes('/examples/')
      ? file.split('/examples/')[1].replace(/\/main\.rs$/, '').replace(/\.rs$/, '')
      : file,
    number: match?.[1] ?? '',
    title: match?.[2]?.trim() ?? file,
    file,
    difficulty: field(doc, 'Difficulty') || field(doc, 'Tingkat'),
    concepts: field(doc, 'Konsep'),
  };
}

function lessonFiles(phaseDir: string): string[] {
  const examples = join(repoRoot, phaseDir, 'examples');
  if (!existsSync(examples)) return [];
  const found: string[] = [];
  for (const entry of readdirSync(examples, { withFileTypes: true }).sort((a, b) =>
    a.name.localeCompare(b.name),
  )) {
    if (entry.isFile() && entry.name.endsWith('.rs')) {
      found.push(join(phaseDir, 'examples', entry.name));
    } else if (entry.isDirectory() && existsSync(join(examples, entry.name, 'main.rs'))) {
      found.push(join(phaseDir, 'examples', entry.name, 'main.rs'));
    }
  }
  return found;
}

function phaseSummary(phaseDir: string): { title: string; summary: string } {
  const readme = join(phaseDir, 'README.md');
  if (!existsSync(join(repoRoot, readme))) return { title: phaseDir, summary: '' };
  const text = read(readme).split('\n');
  const title = (text.find((line) => line.startsWith('# ')) ?? '').replace(/^#\s*/, '');
  const start = text.findIndex((line, index) => index > 0 && line.trim() && !line.startsWith('#'));
  const paragraph: string[] = [];
  for (const line of text.slice(start)) {
    if (!line.trim()) {
      if (paragraph.length) break;
      continue;
    }
    paragraph.push(line.trim());
  }
  return { title: title.replace(/^Fase\s+\d+\s*[—-]\s*/, ''), summary: paragraph.join(' ') };
}

export function getPhases(): Phase[] {
  return readdirSync(repoRoot)
    .filter((entry) => PHASE_DIR.test(entry) && statSync(join(repoRoot, entry)).isDirectory())
    .sort()
    .map((slug) => {
      const { title, summary } = phaseSummary(slug);
      const files = lessonFiles(slug);
      return {
        slug,
        number: slug.slice(0, 2),
        title,
        summary,
        lessons: files.map((file) => parseLesson(file, slug)),
        isGuide: files.length === 0 && existsSync(join(repoRoot, slug, 'installation.md')),
      };
    });
}

export function countRustLines(): number {
  let total = 0;
  const walk = (dir: string) => {
    for (const entry of readdirSync(join(repoRoot, dir), { withFileTypes: true })) {
      if (entry.name === 'target' || entry.name.startsWith('.')) continue;
      const next = join(dir, entry.name);
      if (entry.isDirectory()) walk(next);
      else if (entry.name.endsWith('.rs')) total += read(next).split('\n').length;
    }
  };
  walk('.');
  return total;
}

export interface Project {
  slug: string;
  number: string;
  title: string;
  /** Cargo binary name. */
  bin: string;
  level: string;
  problem: string;
}

export function getProjects(): Project[] {
  const projects = join(repoRoot, 'projects');
  return readdirSync(projects, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && /^\d{2}-/.test(entry.name))
    .sort((a, b) => a.name.localeCompare(b.name))
    .map((entry) => {
      const readme = lines(join('projects', entry.name, 'README.md'));
      const title = (readme.find((line) => line.startsWith('# ')) ?? '').replace(/^#\s*/, '');
      const binLine = readme.find((line) => line.includes('**Bin:**')) ?? '';
      const levelLine = readme.find((line) => line.includes('**Tingkat:**')) ?? '';
      const problemAt = readme.findIndex((line) => line.startsWith('## Masalah'));
      const problem = problemAt >= 0 ? (readme[problemAt + 2] ?? '') : '';
      return {
        slug: entry.name,
        number: entry.name.slice(0, 2),
        title: title.replace(/^Proyek\s+\d+\s*[—-]\s*/, ''),
        bin: (binLine.match(/`([^`]+)`/)?.[1] ?? '').trim(),
        level: levelLine.replace(/^\*\*Tingkat:\*\*\s*/, '').replace(/·.*$/, '').trim(),
        problem: problem.trim(),
      };
    });
}

export interface Exercise {
  slug: string;
  title: string;
  level: string;
  topics: string;
  file: string;
  solution: string;
  run: string;
}

export function getExercises(): Exercise[] {
  const base = join(repoRoot, 'exercises');
  const found: Exercise[] = [];
  for (const level of readdirSync(base, { withFileTypes: true })) {
    if (!level.isDirectory()) continue;
    for (const entry of readdirSync(join(base, level.name), { withFileTypes: true })) {
      if (!entry.isFile() || !entry.name.endsWith('.rs')) continue;
      const file = join('exercises', level.name, entry.name);
      const doc = docBlock(read(file));
      const title = (doc.find((line) => line.startsWith('# ')) ?? '').replace(/^#\s*/, '');
      found.push({
        slug: entry.name.replace(/\.rs$/, '').replace(/^ex_/, ''),
        title,
        level: level.name,
        topics: field(doc, 'Tingkat') || field(doc, 'Prasyarat'),
        file,
        solution: join('exercises', level.name, 'solutions', entry.name),
        run: (doc.find((line) => line.includes('`cargo run')) ?? '').replace(/^.*?`([^`]+)`.*$/, '$1'),
      });
    }
  }
  return found;
}

export interface LabStats {
  phases: number;
  lessons: number;
  examples: number;
  projects: number;
  exercises: number;
  rustLines: number;
}

export function getStats(): LabStats {
  const phases = getPhases();
  const lessons = phases.reduce((sum, phase) => sum + phase.lessons.length, 0);
  return {
    phases: phases.length,
    lessons,
    examples: lessons,
    projects: getProjects().length,
    exercises: getExercises().length,
    rustLines: countRustLines(),
  };
}

/** Raw source of a lesson plus the output block the lesson documents. */
export function getLessonSource(file: string): { code: string; output: string } {
  const source = read(file);
  const outputBlock = source.match(/## Output yang diharapkan\n\/\/!\n\/\/! ```text\n([\s\S]*?)\/\/! ```/);
  const code = source
    .split('\n')
    .filter((line) => !line.startsWith('//!'))
    .join('\n')
    .trim();
  const output = outputBlock
    ? outputBlock[1]
        .split('\n')
        .map((line) => line.replace(/^\/\/! ?/, ''))
        .join('\n')
        .trim()
    : '';
  return { code, output };
}

export function firstLesson(phaseSlug: string): Lesson | undefined {
  return getPhases().find((phase) => phase.slug === phaseSlug)?.lessons[0];
}

export { firstLessonFile };
