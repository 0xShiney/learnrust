/**
 * Shows which lessons the reader has already marked as done.
 *
 * The phase rows carry one tick per real lesson. A finished lesson fills its
 * tick with the accent colour — the same data the docs sidebar and the
 * "lanjutkan belajar" button read, no separate bookkeeping.
 */
const STORAGE_KEY = 'learnrust:progress:v1';

function read(): Set<string> {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return new Set();
    const parsed: unknown = JSON.parse(raw);
    return new Set(
      Array.isArray(parsed) ? parsed.filter((value): value is string => typeof value === 'string') : [],
    );
  } catch {
    return new Set();
  }
}

function paint() {
  const done = read();
  document.querySelectorAll<HTMLElement>('[data-tick]').forEach((tick) => {
    const slug = tick.dataset.slug;
    tick.toggleAttribute('data-done', Boolean(slug && done.has(slug)));
  });
  const note = document.querySelector<HTMLElement>('[data-progress-note]');
  if (note) note.hidden = done.size === 0;
}

export function mount() {
  if (!document.querySelector('[data-tick]')) return;
  paint();

  if ((window as Window & { __labProgressBound?: boolean }).__labProgressBound) return;
  (window as Window & { __labProgressBound?: boolean }).__labProgressBound = true;
  // Another tab marking a lesson done should light up here too.
  window.addEventListener('storage', (event) => {
    if (event.key === STORAGE_KEY) paint();
  });
}
