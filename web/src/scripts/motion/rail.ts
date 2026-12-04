/**
 * "Satu lesson, satu example": a line that draws with the scroll, and whichever
 * step is nearest the middle of the viewport is the one being read.
 *
 * The active step is a reading aid, not decoration: four numbered steps all
 * look equally important until one of them is marked.
 */
import { gsap } from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';

export function mount() {
  const rail = document.querySelector<HTMLElement>('[data-rail]');
  if (!rail) return;

  const steps = gsap.utils.toArray<HTMLElement>('[data-rail-step]', rail);
  const line = document.querySelector<HTMLElement>('[data-rail-line]');
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  const setActive = (step: HTMLElement | null) => {
    steps.forEach((item) => item.toggleAttribute('data-active', item === step));
  };

  steps.forEach((step) => {
    ScrollTrigger.create({
      trigger: step,
      start: 'top center',
      end: 'bottom center',
      onToggle: (self) => {
        if (self.isActive) setActive(step);
      },
    });
  });

  if (!line || reduce) {
    if (line) gsap.set(line, { scaleY: 1, transformOrigin: 'top center' });
    return;
  }

  gsap.fromTo(
    line,
    { scaleY: 0 },
    {
      scaleY: 1,
      ease: 'none',
      transformOrigin: 'top center',
      scrollTrigger: {
        trigger: rail,
        start: 'top 70%',
        end: 'bottom 65%',
        scrub: true,
      },
    },
  );
}
