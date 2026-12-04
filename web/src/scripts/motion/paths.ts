/**
 * The phase map above "Jalur belajar".
 *
 * Hovering or focusing a path lights the phases it actually covers. On a touch
 * screen there is no hover, so the path crossing the middle of the viewport is
 * the one that lights up — the same map, read without a pointer.
 */
import { gsap } from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';

function segments(map: HTMLElement): HTMLElement[] {
  return Array.from(map.querySelectorAll<HTMLElement>('[data-phase-seg]'));
}

function light(map: HTMLElement, from: number, to: number) {
  segments(map).forEach((seg, index) => {
    const inside = index >= from && index <= to;
    seg.toggleAttribute('data-lit', inside);
    seg.toggleAttribute('data-dim', !inside);
  });
}

function clear(map: HTMLElement) {
  segments(map).forEach((seg) => {
    seg.removeAttribute('data-lit');
    seg.removeAttribute('data-dim');
  });
}

export function mount() {
  const map = document.querySelector<HTMLElement>('[data-phase-map]');
  const rows = gsap.utils.toArray<HTMLElement>('[data-path-row]');
  if (!map || !rows.length) return;

  const hoverable = window.matchMedia('(hover: hover) and (pointer: fine)');
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  rows.forEach((row) => {
    const from = Number(row.dataset.rangeFrom ?? '0');
    const to = Number(row.dataset.rangeTo ?? '0');

    const enter = () => {
      light(map, from, to);
      if (reduce) return;
      const link = row.querySelector<HTMLElement>('[data-path-link]');
      if (link) gsap.to(link, { x: 3, duration: 0.2, ease: 'power2.out' });
    };
    const leave = () => {
      clear(map);
      const link = row.querySelector<HTMLElement>('[data-path-link]');
      if (link) gsap.to(link, { x: 0, duration: 0.2, ease: 'power2.out' });
    };

    if (hoverable.matches) {
      row.addEventListener('mouseenter', enter);
      row.addEventListener('mouseleave', leave);
    }
    row.addEventListener('focusin', enter);
    row.addEventListener('focusout', leave);
  });

  if (!hoverable.matches) {
    // Touch: follow the scroll position instead of the pointer.
    rows.forEach((row) => {
      ScrollTrigger.create({
        trigger: row,
        start: 'top center',
        end: 'bottom center',
        onToggle: (self) => {
          if (!self.isActive) return;
          light(map, Number(row.dataset.rangeFrom ?? '0'), Number(row.dataset.rangeTo ?? '0'));
        },
      });
    });
  }
}
