/**
 * Footer wordmark: letters near the pointer lift and turn rust.
 *
 * Decorative by design — the whole wordmark is a "back to top" link, so the
 * effect is a hint that the block is interactive, not the interaction itself.
 * Touch and reduced motion get the static wordmark.
 */
import { gsap } from 'gsap';

const LIFT = -6;

export function mount() {
  const wordmark = document.querySelector<HTMLElement>('[data-foot-wordmark]');
  if (!wordmark) return;

  const letters = Array.from(wordmark.querySelectorAll<HTMLElement>('[data-foot-letter]'));
  if (!letters.length) return;

  const hoverable = window.matchMedia('(hover: hover) and (pointer: fine)').matches;
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (!hoverable || reduce) return;

  const movers = letters.map((letter) => ({
    y: gsap.quickTo(letter, 'y', { duration: 0.25, ease: 'power3.out' }),
    index: Number(letter.dataset.footLetter ?? '0'),
  }));

  const reset = () => {
    letters.forEach((letter) => letter.removeAttribute('data-hot'));
    movers.forEach((mover) => mover.y(0));
  };

  wordmark.addEventListener('pointermove', (event) => {
    const rect = wordmark.getBoundingClientRect();
    const x = event.clientX - rect.left;
    // The pointer affects the letters within roughly one letter of itself:
    // a wave that follows the cursor, not the whole row bouncing.
    const reach = rect.width / letters.length;
    letters.forEach((letter, index) => {
      const centre = ((index + 0.5) / letters.length) * rect.width;
      const distance = Math.abs(x - centre);
      const near = distance < reach * 1.15;
      letter.toggleAttribute('data-hot', near);
      movers[index].y(near ? LIFT * (1 - distance / (reach * 1.15)) : 0);
    });
  });

  wordmark.addEventListener('pointerleave', reset);
  // Keyboard focus should not leave letters stranded mid-lift.
  wordmark.addEventListener('blur', reset);
}
