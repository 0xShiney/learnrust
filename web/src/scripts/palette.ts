/**
 * The ⌘K palette on the landing page.
 *
 * Loaded on first use only: this module, the search client and its index are
 * all fetched when the reader asks for search, so the first paint of `/` stays
 * as small as it was. It searches the same static index the docs dialog uses
 * (`/api/search`), so there is one index and one set of results.
 */
/**
 * The shape the static index returns, narrowed to what this palette renders.
 * The client's own record type also carries parsed hast, which a plain DOM
 * result list does not need.
 */
type Result = { id: string; url: string; type: 'page' | 'heading' | 'text'; content: string };

type Group = { label: string; items: Result[] };

const SECTION_LABEL: Array<[string, string]> = [
  ['/docs/fase/', 'Fase'],
  ['/docs/jalur/', 'Jalur belajar'],
  ['/docs/latihan/', 'Latihan'],
  ['/docs/proyek/', 'Proyek'],
  ['/docs/referensi/', 'Referensi'],
  ['/docs/mulai/', 'Mulai'],
  ['/docs/tentang/', 'Tentang'],
];

let root: HTMLElement | null = null;
let input: HTMLInputElement | null = null;
let list: HTMLElement | null = null;
let empty: HTMLElement | null = null;
let status: HTMLElement | null = null;
let search: ((query: string) => Promise<Result[]>) | null = null;
let results: Result[] = [];
let active = -1;
let lastFocus: HTMLElement | null = null;
let sequence = 0;

function sectionOf(url: string): string {
  const match = SECTION_LABEL.find(([prefix]) => url.startsWith(prefix));
  if (match) return match[1];
  if (url === '/docs' || url === '/docs/') return 'Dokumentasi';
  return 'Dokumentasi';
}

function groupBySection(items: Result[]): Group[] {
  const map = new Map<string, Result[]>();
  for (const item of items) {
    const key = sectionOf(item.url);
    const bucket = map.get(key);
    if (bucket) bucket.push(item);
    else map.set(key, [item]);
  }
  return Array.from(map, ([label, groupItems]) => ({ label, items: groupItems }));
}

function highlight(text: string): string {
  const clean = text.replace(/\s+/g, ' ').trim();
  const escaped = clean.replace(/[&<>]/g, (char) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[char] ?? char);
  // The index keeps the Markdown it indexed; render the marks instead of
  // showing asterisks and backticks to the reader.
  return escaped
    .replace(/\*\*(.+?)\*\*/g, '<mark>$1</mark>')
    .replace(/`([^`]+)`/g, '<code>$1</code>')
    .replace(/\*([^*]+)\*/g, '<em>$1</em>');
}

function render() {
  if (!list || !empty) return;
  list.replaceChildren();

  if (!results.length) {
    empty.hidden = false;
    if (status) status.textContent = input?.value ? 'Tidak ada hasil' : '';
    return;
  }
  empty.hidden = true;
  if (status) status.textContent = `${results.length} hasil`;

  let index = 0;
  for (const section of groupBySection(results)) {
    const heading = document.createElement('li');
    heading.className = 'lab-palette__group';
    heading.setAttribute('role', 'presentation');
    heading.textContent = section.label;
    list.append(heading);

    for (const item of section.items) {
      const row = document.createElement('li');
      row.setAttribute('role', 'presentation');

      const link = document.createElement('a');
      link.href = item.url;
      link.dataset.paletteItem = String(index);
      link.className = 'lab-palette__item';
      link.setAttribute('role', 'option');
      link.setAttribute('aria-selected', String(index === active));
      if (index === active) link.dataset.active = 'true';

      const title = document.createElement('span');
      title.className = 'lab-palette__title';
      title.innerHTML = highlight(item.content);
      link.append(title);

      const kind = document.createElement('span');
      kind.className = 'lab-palette__kind';
      kind.textContent = item.type === 'page' ? 'halaman' : item.type === 'heading' ? 'bagian' : 'teks';
      link.append(kind);

      row.append(link);
      list.append(row);
      index += 1;
    }
  }

  const activeEl = list.querySelector<HTMLElement>('[data-active="true"]');
  activeEl?.scrollIntoView({ block: 'nearest' });
}

function setActive(next: number) {
  if (!results.length) return;
  active = (next + results.length) % results.length;
  render();
}

function close() {
  if (!root) return;
  root.hidden = true;
  document.documentElement.removeAttribute('data-palette-open');
  document.getElementById('konten')?.removeAttribute('inert');
  document.querySelector('body > footer')?.removeAttribute('inert');
  lastFocus?.focus({ preventScroll: true });
  lastFocus = null;
}

async function ensureClient() {
  if (search) return search;
  // The static client reads the index the docs dialog also uses, so search
  // results cannot drift between the landing page and the docs.
  const { staticClient } = await import('fumadocs-core/search/client/orama-static');
  const client = staticClient({ from: '/api/search' });
  search = async (query: string) => (await client.search(query)) as unknown as Result[];
  return search;
}

/**
 * The static index also stores the lesson header block, so a match can be a
 * JSX tag or a `·`-separated metadata line. Those are not useful as results;
 * they are filtered out here rather than in the shared index, which the docs
 * dialog also uses.
 */
const NOISE = /^<|^`[^`]+`\s*·|^Dijalankan dengan|^Sumber:/;

function useful(items: Result[]): Result[] {
  return items.filter((item) => !NOISE.test(item.content.trim()));
}

let timer = 0;

function onInput() {
  const query = (input?.value ?? '').trim();
  window.clearTimeout(timer);
  if (query.length < 2) {
    results = [];
    active = -1;
    render();
    return;
  }
  timer = window.setTimeout(async () => {
    const token = ++sequence;
    try {
      const run = await ensureClient();
      const found = useful(await run(query));
      if (token !== sequence) return;
      results = found;
      active = found.length ? 0 : -1;
      render();
    } catch (error) {
      console.error('[palette]', error);
      if (status) status.textContent = 'Pencarian gagal dimuat';
    }
  }, 120);
}

function build() {
  const wrapper = document.createElement('div');
  wrapper.className = 'lab-palette';
  wrapper.hidden = true;
  wrapper.setAttribute('data-palette-root', '');
  wrapper.innerHTML = `
    <div class="lab-palette__scrim" data-palette-close></div>
    <div class="lab-palette__panel" role="dialog" aria-modal="true" aria-labelledby="lab-palette-label">
      <div class="lab-palette__head">
        <span class="lab-palette__prompt" aria-hidden="true">$</span>
        <label id="lab-palette-label" class="sr-only" for="lab-palette-input">Cari dokumentasi</label>
        <input id="lab-palette-input" data-palette-input type="search" autocomplete="off" spellcheck="false"
          placeholder="Cari lesson, latihan, referensi…" />
        <kbd class="lab-kbd">Esc</kbd>
      </div>
      <ul class="lab-palette__list" data-palette-list role="listbox" aria-label="Hasil pencarian"></ul>
      <p class="lab-palette__empty" data-palette-empty hidden>Belum ada hasil. Coba kata lain, misalnya “ownership”.</p>
      <p class="sr-only" data-palette-status aria-live="polite"></p>
      <div class="lab-palette__foot">
        <span><kbd>↑</kbd><kbd>↓</kbd> pilih</span>
        <span><kbd>Enter</kbd> buka</span>
        <span><kbd>Esc</kbd> tutup</span>
      </div>
    </div>
  `;
  document.body.append(wrapper);
  root = wrapper;
  input = wrapper.querySelector<HTMLInputElement>('[data-palette-input]');
  list = wrapper.querySelector<HTMLElement>('[data-palette-list]');
  empty = wrapper.querySelector<HTMLElement>('[data-palette-empty]');
  status = wrapper.querySelector<HTMLElement>('[data-palette-status]');

  wrapper.querySelectorAll('[data-palette-close]').forEach((el) => el.addEventListener('click', close));

  input?.addEventListener('input', onInput);
  input?.addEventListener('keydown', (event) => {
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      setActive(active + 1);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      setActive(active - 1);
    } else if (event.key === 'Enter') {
      const target = results[active];
      if (target) {
        event.preventDefault();
        window.location.href = target.url;
      }
    } else if (event.key === 'Escape') {
      event.preventDefault();
      close();
    }
  });

  // Links are reachable with Tab too, so the palette is usable without arrows.
  wrapper.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      close();
    }
  });

  return wrapper;
}

export function openPalette() {
  const wrapper = root ?? build();
  lastFocus = document.activeElement as HTMLElement | null;
  wrapper.hidden = false;
  document.documentElement.setAttribute('data-palette-open', '');
  document.getElementById('konten')?.setAttribute('inert', '');
  document.querySelector('body > footer')?.setAttribute('inert', '');
  input?.focus({ preventScroll: true });
  input?.select();
  if (!results.length) render();
}
