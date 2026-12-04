/**
 * Declarative entrance animations for the landing page.
 *
 * Markup asks for an animation with an attribute; this module is the only place
 * that knows how it runs. Everything here is `once: true` — content that has
 * already been read should not perform again on the way back up.
 */
import { gsap } from 'gsap';
import { SplitText } from 'gsap/SplitText';
import { DUR, LAB_OUT, RISE } from './tokens';

const STAGGER = 0.05;
const START = 'top 88%';

function trigger(el: Element) {
  return { trigger: el, start: START, once: true } as const;
}

/** Fade + rise a single element. */
function reveal(el: HTMLElement) {
  gsap.fromTo(
    el,
    { opacity: 0, y: RISE },
    {
      opacity: 1,
      y: 0,
      duration: DUR.entrance,
      ease: LAB_OUT,
      scrollTrigger: trigger(el),
      onComplete: () => {
        // Hand the element back to CSS: the pre-JS rule keeps it hidden while
        // `data-reveal` is present.
        el.removeAttribute('data-reveal');
        gsap.set(el, { clearProps: 'opacity,transform' });
      },
    },
  );
}

/** Fade + rise the direct children of a container, 50ms apart. */
function revealStagger(group: HTMLElement) {
  const children = gsap.utils.toArray<HTMLElement>(group.children);
  if (!children.length) return;
  gsap.fromTo(
    children,
    { opacity: 0, y: RISE },
    {
      opacity: 1,
      y: 0,
      duration: DUR.entrance,
      ease: LAB_OUT,
      stagger: STAGGER,
      scrollTrigger: trigger(group),
      onComplete: () => {
        group.removeAttribute('data-reveal-stagger');
        gsap.set(children, { clearProps: 'opacity,transform' });
      },
    },
  );
}

/**
 * Split a heading into lines behind a mask and lift them into place.
 * `aria: 'auto'` keeps the real text available to screen readers, and the
 * split is reverted once the animation finishes so later resizes and text
 * selection see the original element.
 */
function splitLines(el: HTMLElement) {
  const split = SplitText.create(el, {
    type: 'lines',
    mask: 'lines',
    linesClass: 'lab-line',
    aria: 'auto',
  });

  gsap.set(el, { opacity: 1 });

  gsap.fromTo(
    split.lines,
    { yPercent: 110 },
    {
      yPercent: 0,
      duration: DUR.split,
      ease: LAB_OUT,
      stagger: 0.08,
      scrollTrigger: trigger(el),
      onComplete: () => {
        el.removeAttribute('data-split');
        split.revert();
      },
    },
  );
}

/**
 * A number rising out of its own mask. No counting: the value in the DOM is
 * already the real total, and a statistic that is briefly wrong is worse than
 * one that does not animate.
 */
function riseNumber(el: HTMLElement) {
  gsap.fromTo(
    el,
    { yPercent: 105 },
    {
      yPercent: 0,
      duration: DUR.entrance,
      ease: LAB_OUT,
      scrollTrigger: trigger(el),
    },
  );
}

/**
 * A hairline that draws itself from the left. Used on section rules, where the
 * line is the only thing that says "a new section starts here".
 */
function drawRule(el: HTMLElement) {
  gsap.fromTo(
    el,
    { scaleX: 0 },
    {
      scaleX: 1,
      duration: DUR.entrance,
      ease: LAB_OUT,
      transformOrigin: 'left center',
      scrollTrigger: trigger(el),
      onComplete: () => {
        el.removeAttribute('data-rule');
        gsap.set(el, { clearProps: 'transform' });
      },
    },
  );
}

/**
 * Reduced motion: show the finished state and animate nothing. The CSS that
 * hides these elements is already gated on `no-preference`, but GSAP would
 * still write its own start values, so the attributes are removed here.
 */
function showEverything() {
  document
    .querySelectorAll<HTMLElement>('[data-reveal], [data-split], [data-rule], [data-reveal-stagger]')
    .forEach((el) => {
      el.removeAttribute('data-reveal');
      el.removeAttribute('data-split');
      el.removeAttribute('data-rule');
      el.removeAttribute('data-reveal-stagger');
      gsap.set(el, { clearProps: 'opacity,transform' });
      gsap.set(el.children, { clearProps: 'opacity,transform' });
    });
  document
    .querySelectorAll<HTMLElement>('[data-stat-value]')
    .forEach((el) => gsap.set(el, { clearProps: 'transform' }));
}

export function mount() {
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    showEverything();
    return;
  }

  const run = () => {
    gsap.utils.toArray<HTMLElement>('[data-reveal-stagger]').forEach(revealStagger);
    gsap.utils.toArray<HTMLElement>('[data-reveal]').forEach(reveal);
    gsap.utils.toArray<HTMLElement>('[data-split]').forEach(splitLines);
    gsap.utils.toArray<HTMLElement>('[data-rule]').forEach(drawRule);
    gsap.utils.toArray<HTMLElement>('[data-stat-value]').forEach(riseNumber);
  };

  // Split by line needs the real font metrics; splitting against the fallback
  // face produces lines that re-wrap once Geist loads.
  document.fonts.ready.then(run).catch(run);
}
