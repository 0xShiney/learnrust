/**
 * One source of truth for motion values on the landing page.
 *
 * The easing curve is the same `EASE_OUT` that `lib/ease.ts` gives the React
 * islands and the same `--ease-out` the CSS uses, so a Button press and a
 * section reveal share a character instead of two dialects of "smooth".
 */
import { gsap } from 'gsap';
import { CustomEase } from 'gsap/CustomEase';

/** Seconds. Micro is press/hover feedback; entrance is a section arriving. */
export const DUR = {
  micro: 0.14,
  ui: 0.22,
  uiSlow: 0.28,
  entrance: 0.6,
  split: 0.72,
} as const;

/** 0.16, 1, 0.3, 1 — identical to `EASE_OUT` in lib/ease.ts. */
export const EASE_OUT_BEZIER = '0.16, 1, 0.3, 1';
export const EASE_OUT = `cubic-bezier(${EASE_OUT_BEZIER})`;

/** Name registered with GSAP's CustomEase. */
export const LAB_OUT = 'lab-out';

/** Distance, in px, that revealed content travels. Small on purpose: it reads
 * as settling into place, not as an entrance from off-screen. */
export const RISE = 12;

let registered = false;

/** Idempotent: called once per page load, safe on router navigations. */
export function registerEase() {
  if (registered) return;
  gsap.registerPlugin(CustomEase);
  CustomEase.create(LAB_OUT, EASE_OUT_BEZIER);
  registered = true;
}
