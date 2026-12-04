/**
 * Motion lifecycle for the landing page.
 *
 * `ClientRouter` swaps the document body without reloading, so every listener
 * and ScrollTrigger created here is torn down on `astro:before-swap`. The header
 * is the one element that survives a swap (`transition:persist`), so its module
 * binds itself once and only refreshes its measurements on later navigations.
 */
import { gsap } from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { SplitText } from 'gsap/SplitText';
import { registerEase } from './tokens';
import { mount as mountCopy } from './copy';
import { mount as mountFooter } from './footer';
import { mount as mountHero } from './hero';
import { mount as mountNav } from './nav';
import { mount as mountPaths } from './paths';
import { mount as mountProgress } from './progress';
import { mount as mountRail } from './rail';
import { mount as mountReveal } from './reveal';
import { mount as mountTheme } from './theme';
import { mount as mountTyped } from './typed';

gsap.registerPlugin(ScrollTrigger, SplitText);

const jobs = [
  mountTheme,
  mountNav,
  mountHero,
  mountReveal,
  mountRail,
  mountPaths,
  mountTyped,
  mountProgress,
  mountCopy,
  mountFooter,
];

let initializedPath: string | null = null;

function init() {
  // `astro:page-load` can arrive after the bundle already initialised this
  // document (a late script on a slow connection). Binding twice would double
  // every listener, so the pathname is the guard.
  if (initializedPath === location.pathname) return;
  initializedPath = location.pathname;

  registerEase();
  for (const job of jobs) {
    try {
      job();
    } catch (error) {
      // One broken module must not take the whole page's motion down.
      console.error('[motion]', error);
    }
  }
  document.documentElement.classList.add('motion-ready');
  ScrollTrigger.refresh();
}

function teardown() {
  initializedPath = null;
  // Every trigger on the page belongs to the document being replaced.
  ScrollTrigger.getAll().forEach((trigger) => trigger.kill());
  document.querySelectorAll('[data-theme-sweep]').forEach((el) => el.remove());
}

document.addEventListener('astro:page-load', init);
document.addEventListener('astro:before-swap', teardown);

// Islands that change the page height (the FAQ) ask for a re-measure instead
// of importing GSAP themselves.
window.addEventListener('lab:layout-change', () => ScrollTrigger.refresh());
// Web fonts change line heights; triggers measured before that are wrong.
document.fonts?.ready.then(() => ScrollTrigger.refresh());

// The first load also fires `astro:page-load`; this guard only covers the case
// where the bundle loads after that event (slow network, deferred script).
if (document.readyState !== 'loading' && initializedPath === null) {
  init();
}
