/**
 * Hero entrance and the code window's "run" animation.
 *
 * Two rules shaped this file:
 *  - the headline is the LCP element on a phone, so the split-line entrance
 *    only runs from 768px up. Small screens get a plain fade, which paints the
 *    text immediately.
 *  - the entrance happens once per session. Coming back to the landing page
 *    should feel instant, not like sitting through the intro again.
 */
import { gsap } from 'gsap';
import { SplitText } from 'gsap/SplitText';
import { DUR, LAB_OUT, RISE } from './tokens';

const SESSION_KEY = 'learnrust:hero:v1';

function seen(): boolean {
  try {
    return sessionStorage.getItem(SESSION_KEY) === '1';
  } catch {
    return false;
  }
}

function remember() {
  try {
    sessionStorage.setItem(SESSION_KEY, '1');
  } catch {
    // A session without storage still animates; it just cannot remember.
  }
}

function reduce() {
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/* ---------------------------------- hero ---------------------------------- */

function mountHero() {
  const hero = document.querySelector<HTMLElement>('[data-hero]');
  if (!hero) return;

  const title = hero.querySelector<HTMLElement>('[data-hero-title]');
  const parts = gsap.utils.toArray<HTMLElement>('[data-hero-part]');

  const replay = seen();
  remember();

  if (reduce()) {
    gsap.set([title, ...parts].filter(Boolean), { opacity: 1, clearProps: 'transform' });
    return;
  }

  if (replay) {
    // Second visit in this session: a short fade, no choreography.
    gsap.fromTo(
      [title, ...parts].filter(Boolean),
      { opacity: 0 },
      { opacity: 1, duration: 0.15, ease: LAB_OUT, stagger: 0.02 },
    );
    return;
  }

  const lines = window.matchMedia('(min-width: 768px)').matches && title;

  if (title) {
    if (lines) {
      const split = SplitText.create(title, {
        type: 'lines',
        mask: 'lines',
        linesClass: 'lab-line',
        aria: 'auto',
      });
      gsap.fromTo(
        split.lines,
        { yPercent: 110 },
        {
          yPercent: 0,
          duration: DUR.split,
          ease: LAB_OUT,
          stagger: 0.08,
          // `revert()` restores the original innerHTML, which replaces the
          // serif span's children — including the underline. So the underline
          // is drawn after the revert, on the element that survives it.
          onComplete: () => {
            split.revert();
            drawUnderline();
          },
        },
      );
    } else {
      gsap.fromTo(title, { opacity: 0 }, { opacity: 1, duration: 0.3, ease: LAB_OUT });
      drawUnderline();
    }
  }

  function drawUnderline() {
    // Looked up at call time: SplitText's revert rebuilds the heading's inner
    // markup, so the node captured before the split no longer exists.
    const underline = document.querySelector<HTMLElement>('[data-hero-underline]');
    if (!underline) return;
    gsap.fromTo(
      underline,
      { scaleX: 0 },
      { scaleX: 1, duration: DUR.entrance, ease: LAB_OUT, transformOrigin: 'left center' },
    );
  }

  gsap.fromTo(
    parts,
    { opacity: 0, y: RISE },
    { opacity: 1, y: 0, duration: DUR.entrance, ease: LAB_OUT, stagger: 0.05, delay: 0.18 },
  );


}

/* -------------------------------- code window ------------------------------ */

function playCode(root: HTMLElement) {
  const command = root.querySelector<HTMLElement>('[data-code-command-text]');
  const output = root.querySelector<HTMLElement>('[data-code-output]');
  const lines = output ? gsap.utils.toArray<HTMLElement>('[data-code-line]', output) : [];
  const full = command?.dataset.codeFull ?? '';

  if (!command || reduce()) {
    if (command) command.textContent = full;
    gsap.set(lines, { opacity: 1 });
    return;
  }

  const typing = { value: '' };
  command.textContent = '';
  gsap.set(lines, { opacity: 0 });

  gsap.to(typing, {
    value: full,
    duration: Math.min(0.7, Math.max(0.32, full.length * 0.018)),
    ease: 'none',
    onUpdate: () => {
      if (command) command.textContent = typing.value;
    },
    onComplete: () => {
      if (command) command.textContent = full;
      gsap.to(lines, {
        opacity: 1,
        duration: DUR.ui,
        ease: LAB_OUT,
        stagger: 0.06,
        // A terminal prints as the program runs; the delay reads as execution.
        delay: 0.12,
      });
    },
  });
}

function mountCode() {
  const roots = document.querySelectorAll<HTMLElement>('[data-code-play]');

  roots.forEach((root) => {
    if (root.dataset.codeBound === '1') return;
    root.dataset.codeBound = '1';

    root.querySelectorAll<HTMLElement>('[data-code-replay]').forEach((button) => {
      button.addEventListener('click', () => playCode(root));
    });

    if (reduce()) return;
    // The first play waits until the window is on screen, so the animation is
    // not spent while the reader is still looking at the headline.
    playWhenVisible(root);
  });
}

/** Run the typing once, the first time the window enters the viewport. */
function playWhenVisible(el: HTMLElement) {
  const observer = new IntersectionObserver(
    (entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return;
      observer.disconnect();
      playCode(el);
    },
    { rootMargin: '0px 0px -15% 0px' },
  );
  observer.observe(el);
}

export function mount() {
  mountHero();
  mountCode();
}
