/**
 * Types a list of lines, one after another, when the block scrolls into view.
 *
 * The full text is in the HTML; this only replays it. Two things it refuses to
 * do: invent output (these are the repo's real commands) and claim success
 * (no ticks appear afterwards — typing is the whole animation).
 */
import { gsap } from 'gsap';
import { DUR, LAB_OUT } from './tokens';

const CHAR_MS = 0.018;

function typeLines(root: HTMLElement) {
  const lines = Array.from(root.querySelectorAll<HTMLElement>('[data-type-text]'));
  const caret = root.querySelector<HTMLElement>('[data-typed-caret]');
  if (!lines.length) return;

  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const originals = lines.map((line) => line.textContent ?? '');

  if (reduce) return;

  lines.forEach((line) => {
    line.textContent = '';
  });

  if (caret) {
    const last = lines[lines.length - 1];
    last.parentElement?.append(caret);
  }

  let index = 0;
  const next = () => {
    if (index >= lines.length) {
      // Park the caret at the end of the last command.
      gsap.to(caret, { opacity: 0, duration: DUR.ui, ease: LAB_OUT, delay: 0.6 });
      return;
    }
    const line = lines[index];
    const target = originals[index];
    const counter = { chars: 0 };
    index += 1;

    gsap.to(counter, {
      chars: target.length,
      duration: Math.min(0.6, Math.max(0.12, target.length * CHAR_MS)),
      ease: 'none',
      onUpdate: () => {
        line.textContent = target.slice(0, Math.round(counter.chars));
      },
      onComplete: () => {
        line.textContent = target;
        next();
      },
    });
  };

  next();
}

export function mount() {
  const roots = document.querySelectorAll<HTMLElement>('[data-typed]');
  if (!roots.length) return;
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;

  roots.forEach((root) => {
    const observer = new IntersectionObserver(
      (entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return;
        observer.disconnect();
        typeLines(root);
      },
      { rootMargin: '0px 0px -12% 0px' },
    );
    observer.observe(root);
  });
}
