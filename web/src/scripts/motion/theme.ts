/**
 * Theme switching for the whole site.
 *
 * The class and the `theme` storage key are the ones the Fumadocs provider
 * reads, so the landing page and the docs cannot disagree. When the browser
 * supports View Transitions the new theme is revealed as a circle growing from
 * the button that was pressed; otherwise the class flips and that is that.
 */

const KEY = 'theme';
const SWEEP_MS = 420;
const STYLE_ID = 'lab-theme-sweep';

function prefersReduced() {
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/** Keep `<meta name="theme-color">` in step with the paper colour. */
function syncThemeColor() {
  const meta = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
  if (!meta) return;
  const bg = getComputedStyle(document.documentElement).getPropertyValue('--lab-bg').trim();
  if (bg) meta.content = bg;
}

export function setTheme(dark: boolean, persist = true) {
  document.documentElement.classList.toggle('dark', dark);
  if (persist) {
    try {
      localStorage.setItem(KEY, dark ? 'dark' : 'light');
    } catch {
      // Storage is optional: the theme still applies for this page view.
    }
  }
  syncThemeColor();
}

function isDark() {
  return document.documentElement.classList.contains('dark');
}

function sweepStyle(x: number, y: number, radius: number) {
  let style = document.getElementById(STYLE_ID);
  if (!style) {
    style = document.createElement('style');
    style.id = STYLE_ID;
    document.head.append(style);
  }
  style.textContent = `
    ::view-transition-old(root), ::view-transition-new(root) { animation: none; mix-blend-mode: normal; }
    ::view-transition-old(root) { z-index: 1; }
    ::view-transition-new(root) { z-index: 2; animation: lab-theme-sweep ${SWEEP_MS}ms cubic-bezier(0.16, 1, 0.3, 1); }
    @keyframes lab-theme-sweep {
      from { clip-path: circle(0px at ${x}px ${y}px); }
      to { clip-path: circle(${radius}px at ${x}px ${y}px); }
    }
  `;
}

function toggle(button: HTMLElement) {
  const next = !isDark();
  const startViewTransition = (
    document as Document & { startViewTransition?: (cb: () => void) => { finished: Promise<void> } }
  ).startViewTransition;

  if (!startViewTransition || prefersReduced()) {
    setTheme(next);
    return;
  }

  const rect = button.getBoundingClientRect();
  const x = rect.left + rect.width / 2;
  const y = rect.top + rect.height / 2;
  const radius = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));

  sweepStyle(x, y, radius);
  const transition = startViewTransition.call(document, () => setTheme(next));
  transition.finished.finally(() => {
    document.getElementById(STYLE_ID)?.remove();
  });
}

export function mount() {
  // The header persists across navigations, so the handler is attached once and
  // remembered on the element itself. Footers are re-created, so they rebind.
  document.querySelectorAll<HTMLElement>('[data-theme-toggle]').forEach((button) => {
    if (button.dataset.themeBound === '1') {
      button.dataset.themeDark = String(isDark());
      return;
    }
    button.dataset.themeBound = '1';
    button.dataset.themeDark = String(isDark());
    button.addEventListener('click', () => {
      toggle(button);
      document
        .querySelectorAll<HTMLElement>('[data-theme-toggle]')
        .forEach((other) => (other.dataset.themeDark = String(!isDark())));
    });
  });

  syncThemeColor();

  if (!(window as Window & { __labThemeStorage?: boolean }).__labThemeStorage) {
    (window as Window & { __labThemeStorage?: boolean }).__labThemeStorage = true;
    window.addEventListener('storage', (event) => {
      if (event.key !== KEY) return;
      setTheme(event.newValue === 'dark', false);
    });
  }
}
