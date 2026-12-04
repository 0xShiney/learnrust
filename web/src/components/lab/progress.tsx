import { useCallback, useEffect, useState } from 'react';

const STORAGE_KEY = 'learnrust:progress:v1';

export type LessonRef = { slug: string; label: string };

function readProgress(): string[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.filter((value): value is string => typeof value === 'string') : [];
  } catch {
    return [];
  }
}

function writeProgress(slugs: string[]) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(slugs));
  } catch {
    // Private mode or a full quota: the lesson still works without progress.
  }
}

function useProgress() {
  const [done, setDone] = useState<string[] | null>(null);

  useEffect(() => {
    setDone(readProgress());
    const sync = (event: StorageEvent) => {
      if (event.key === STORAGE_KEY) setDone(readProgress());
    };
    window.addEventListener('storage', sync);
    return () => window.removeEventListener('storage', sync);
  }, []);

  const toggle = useCallback((slug: string) => {
    const current = readProgress();
    const next = current.includes(slug)
      ? current.filter((value) => value !== slug)
      : [...current, slug];
    writeProgress(next);
    setDone(next);
  }, []);

  return { done, toggle };
}

/**
 * Progress lives in localStorage: no account, no server, and the docs say so.
 */
export function LessonProgress({ slug, title }: { slug: string; title?: string }) {
  const { done, toggle } = useProgress();
  if (!done) {
    return <div className="mt-8 h-11 rounded-lg border border-fd-border" aria-hidden="true" />;
  }

  const completed = done.includes(slug);
  return (
    <div className="mt-10 flex flex-wrap items-center gap-x-4 gap-y-2 rounded-lg border border-fd-border bg-fd-card px-4 py-3">
      <button
        type="button"
        onClick={() => toggle(slug)}
        aria-pressed={completed}
        className={`inline-flex h-8 items-center gap-2 rounded-md border px-3 text-[13px] font-medium transition-colors ${
          completed
            ? 'border-fd-primary bg-fd-primary text-fd-primary-foreground'
            : 'border-fd-border hover:bg-fd-accent'
        }`}
      >
        <span aria-hidden="true">{completed ? '✓' : '○'}</span>
        {completed ? 'Sudah selesai' : 'Tandai selesai'}
      </button>
      <p className="text-[12.5px] text-fd-muted-foreground">
        {completed && title ? `${title} tersimpan sebagai selesai. ` : ''}
        Progres disimpan di browser ini (localStorage), bukan di server.
      </p>
    </div>
  );
}

export function PathProgress({ items }: { items: LessonRef[] }) {
  const { done, toggle } = useProgress();
  const total = items.length;
  const completed = done ? items.filter((item) => done.includes(item.slug)).length : 0;
  const percent = total > 0 ? Math.round((completed / total) * 100) : 0;

  return (
    <div className="not-prose my-6 rounded-xl border border-fd-border bg-fd-card p-4">
      <div className="flex items-center justify-between gap-4">
        <p className="text-[13px] font-medium">
          Progres jalur ini
          <span className="ml-2 font-mono text-[12px] text-fd-muted-foreground">
            {completed}/{total} lesson
          </span>
        </p>
        <span className="font-mono text-[12px] text-fd-muted-foreground">{percent}%</span>
      </div>
      <div
        role="progressbar"
        aria-valuenow={percent}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-label="Lesson selesai di jalur ini"
        className="mt-3 h-1.5 overflow-hidden rounded-full bg-fd-border"
      >
        <div
          className="h-full rounded-full bg-fd-primary transition-[width] duration-300"
          style={{ width: `${percent}%` }}
        />
      </div>

      <ol className="mt-4 divide-y divide-fd-border">
        {items.map((item, index) => {
          const isDone = done?.includes(item.slug) ?? false;
          return (
            <li key={item.slug} className="flex items-center gap-3 py-2">
              <span className="w-5 font-mono text-[11px] text-fd-muted-foreground">
                {String(index + 1).padStart(2, '0')}
              </span>
              <a href={item.slug} className="flex-1 text-[13px] hover:underline">
                {item.label}
              </a>
              <button
                type="button"
                onClick={() => toggle(item.slug)}
                aria-pressed={isDone}
                aria-label={`Tandai ${item.label} ${isDone ? 'belum selesai' : 'selesai'}`}
                className={`grid size-6 place-items-center rounded-full border text-[11px] ${
                  isDone
                    ? 'border-fd-primary bg-fd-primary text-fd-primary-foreground'
                    : 'border-fd-border text-fd-muted-foreground hover:bg-fd-accent'
                }`}
              >
                <span aria-hidden="true">{isDone ? '✓' : ''}</span>
              </button>
            </li>
          );
        })}
      </ol>
      <p className="mt-3 border-t border-fd-border pt-3 text-[12px] text-fd-muted-foreground">
        Progres disimpan di browser ini (localStorage). Tidak perlu akun, dan tidak ada data yang
        dikirim ke server.
      </p>
    </div>
  );
}

/** Sidebar footer: how far the reader has walked through the whole lab. */
export function ProgressRail() {
  const { done } = useProgress();
  if (!done) return null;
  return (
    <p className="px-2 py-1 text-[11.5px] text-fd-muted-foreground">
      <span className="font-mono">{done.length}</span> lesson ditandai selesai di browser ini
    </p>
  );
}
