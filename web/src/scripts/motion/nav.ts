/**
 * Header behaviour: condense on scroll, a line that follows the pointer between
 * section links, scroll progress, the mobile sheet, and the navigation bar.
 *
 * The header element survives `ClientRouter` swaps, so every listener here is
 * attached once and guarded by `data-nav-bound`. Measurements (section offsets)
 * are the exception: they are refreshed on each page load.
 */
import { gsap } from 'gsap';
import { DUR, LAB_OUT } from './tokens';

const CONDENSE_AT = 24;
const HIDE_AFTER = 200;
const SECTIONS = ['fase', 'jalur', 'latihan', 'proyek'] as const;

type Link = HTMLAnchorElement;

let activeSection: string | null = null;

function links(root: ParentNode): Link[] {
  return Array.from(root.querySelectorAll<Link>('[data-nav-link]'));
}

/** Sections are only on the landing page; a docs page has no spy targets. */
function spyTargets(): HTMLElement[] {
  return SECTIONS.map((id) => document.getElementById(id)).filter(
    (el): el is HTMLElement => el !== null,
  );
}

/* ------------------------------- indicator ------------------------------- */

function moveIndicator(nav: HTMLElement, link: Link | null) {
  const indicator = nav.querySelector<HTMLElement>('[data-nav-indicator]');
  if (!indicator) return;
  if (!link) {
    gsap.to(indicator, { opacity: 0, duration: DUR.micro, ease: LAB_OUT });
    return;
  }
  const navBox = nav.getBoundingClientRect();
  const box = link.getBoundingClientRect();
  gsap.to(indicator, {
    opacity: 1,
    x: box.left - navBox.left,
    width: box.width,
    duration: DUR.ui,
    ease: LAB_OUT,
  });
}

function activeLink(): Link | null {
  if (!activeSection) return null;
  return document.querySelector<Link>(`[data-nav-link][data-spy="${activeSection}"]`);
}

function bindIndicator(nav: HTMLElement) {
  const list = nav.querySelector<HTMLElement>('ul');
  if (!list) return;
  const items = links(nav);

  items.forEach((link) => {
    const to = () => {
      if (link.dataset.spy) moveIndicator(nav, link);
    };
    link.addEventListener('mouseenter', to);
    link.addEventListener('focus', to);
    // Latihan and Proyek sit side by side in one section, so the scroll
    // observer cannot tell them apart after an anchor jump. The link that was
    // actually pressed is the one the reader meant.
    link.addEventListener('click', () => {
      if (!link.dataset.spy) return;
      activeSection = link.dataset.spy;
      items.forEach((item) => item.setAttribute('aria-current', String(item === link)));
      moveIndicator(nav, link);
    });
  });

  list.addEventListener('mouseleave', () => moveIndicator(nav, activeLink()));
  // Keyboard users tab out of the nav: put the line back on the active section.
  nav.addEventListener('focusout', (event) => {
    const next = event.relatedTarget as Node | null;
    if (!next || !nav.contains(next)) moveIndicator(nav, activeLink());
  });

  // Position it before the first paint of a hover so it never slides in from 0.
  const current = activeLink();
  if (current) {
    const navBox = nav.getBoundingClientRect();
    const box = current.getBoundingClientRect();
    gsap.set(nav.querySelector('[data-nav-indicator]'), {
      x: box.left - navBox.left,
      width: box.width,
      opacity: 1,
    });
  }
}

/* -------------------------------- scrollspy ------------------------------- */

let observer: IntersectionObserver | null = null;

function bindSpy(nav: HTMLElement) {
  observer?.disconnect();
  const targets = spyTargets();
  if (!targets.length) return;

  // A band across the middle of the viewport: whichever section is crossing it
  // is the one the reader is looking at.
  observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          activeSection = entry.target.id;
          moveIndicator(nav, activeLink());
          links(nav).forEach((link) => {
            const on = link.dataset.spy === activeSection;
            link.toggleAttribute('aria-current', on);
            if (on) link.setAttribute('aria-current', 'true');
          });
        }
      }
    },
    { rootMargin: '-45% 0px -45% 0px', threshold: 0 },
  );

  targets.forEach((target) => observer?.observe(target));
}

/* -------------------------------- condense -------------------------------- */

function bindScroll(header: HTMLElement) {
  const progress = header.querySelector<HTMLElement>('[data-nav-progress]');
  const mobile = window.matchMedia('(max-width: 767px)');

  if (progress) {
    gsap.fromTo(
      progress,
      { scaleX: 0 },
      {
        scaleX: 1,
        ease: 'none',
        transformOrigin: 'left center',
        scrollTrigger: {
          trigger: document.documentElement,
          start: 'top top',
          end: 'bottom bottom',
          scrub: 0.2,
        },
      },
    );
  }

  let lastY = window.scrollY;
  const onScroll = () => {
    const y = window.scrollY;
    header.toggleAttribute('data-condensed', y > CONDENSE_AT);

    // On a phone the bar gets out of the way while reading down the page.
    if (mobile.matches && !document.documentElement.hasAttribute('data-nav-open')) {
      const goingDown = y > lastY;
      const hidden = goingDown && y > HIDE_AFTER;
      header.toggleAttribute('data-hidden', hidden);
    } else {
      header.removeAttribute('data-hidden');
    }

    lastY = y;
  };

  onScroll();
  window.addEventListener('scroll', onScroll, { passive: true });
  return () => window.removeEventListener('scroll', onScroll);
}

/* --------------------------------- sheet ---------------------------------- */

let sheetCleanup: (() => void) | null = null;

function bindSheet(header: HTMLElement, sheet: HTMLElement, toggle: HTMLButtonElement) {
  const panel = sheet.querySelector<HTMLElement>('[data-sheet-panel]');
  const items = sheet.querySelectorAll<HTMLElement>('[data-sheet-item]');
  const main = document.getElementById('konten');
  const footer = document.querySelector('body > footer');
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  let open = false;

  const setInert = (on: boolean) => {
    [main, footer].forEach((el) => {
      if (!el) return;
      if (on) el.setAttribute('inert', '');
      else el.removeAttribute('inert');
    });
  };

  const show = () => {
    if (open) return;
    open = true;
    document.documentElement.setAttribute('data-nav-open', '');
    sheet.hidden = false;
    toggle.setAttribute('aria-expanded', 'true');
    document.body.style.overflow = 'hidden';
    setInert(true);

    if (reduce) {
      gsap.set(sheet, { clipPath: 'inset(0 0 0% 0)' });
      gsap.set(items, { opacity: 1, y: 0 });
    } else {
      gsap.fromTo(
        sheet,
        { clipPath: 'inset(0 0 100% 0)' },
        { clipPath: 'inset(0 0 0% 0)', duration: DUR.uiSlow, ease: LAB_OUT },
      );
      gsap.fromTo(
        items,
        { opacity: 0, y: 10 },
        { opacity: 1, y: 0, duration: DUR.ui, ease: LAB_OUT, stagger: 0.04, delay: 0.06 },
      );
    }
    (panel?.querySelector<HTMLElement>('a, button') ?? panel)?.focus({ preventScroll: true });
  };

  const hide = (restoreFocus = true) => {
    if (!open) return;
    open = false;
    document.documentElement.removeAttribute('data-nav-open');
    toggle.setAttribute('aria-expanded', 'false');
    document.body.style.overflow = '';
    setInert(false);
    const finish = () => {
      sheet.hidden = true;
    };
    if (reduce) finish();
    else gsap.to(sheet, { clipPath: 'inset(0 0 100% 0)', duration: DUR.ui, ease: LAB_OUT, onComplete: finish });
    if (restoreFocus) toggle.focus({ preventScroll: true });
  };

  toggle.addEventListener('click', () => (open ? hide() : show()));
  sheet.querySelectorAll<HTMLElement>('[data-sheet-close]').forEach((button) => {
    button.addEventListener('click', () => hide());
  });
  // Following a link inside the sheet closes it before the route changes.
  sheet.querySelectorAll('a').forEach((link) => link.addEventListener('click', () => hide(false)));

  const onKey = (event: KeyboardEvent) => {
    if (!open) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      hide();
      return;
    }
    if (event.key !== 'Tab' || !panel) return;
    const focusable = Array.from(
      sheet.querySelectorAll<HTMLElement>('a[href], button:not([disabled]), input, [tabindex]:not([tabindex="-1"])'),
    ).filter((el) => el.offsetParent !== null);
    if (!focusable.length) return;
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  };

  document.addEventListener('keydown', onKey);

  sheetCleanup = () => {
    document.removeEventListener('keydown', onKey);
    document.body.style.overflow = '';
    setInert(false);
    document.documentElement.removeAttribute('data-nav-open');
    sheet.hidden = true;
  };
}

/* -------------------------------- palette --------------------------------- */

function bindSearch() {
  const open = () => {
    import('../palette')
      .then(({ openPalette }) => openPalette())
      .catch((error) => console.error('[palette]', error));
  };

  document.querySelectorAll<HTMLElement>('[data-palette-open]').forEach((button) => {
    if (button.dataset.paletteBound === '1') return;
    button.dataset.paletteBound = '1';
    button.addEventListener('click', open);
  });

  if ((window as Window & { __labPaletteKey?: boolean }).__labPaletteKey) return;
  (window as Window & { __labPaletteKey?: boolean }).__labPaletteKey = true;
  document.addEventListener('keydown', (event) => {
    const key = event.key.toLowerCase();
    if (key === 'k' && (event.metaKey || event.ctrlKey)) {
      event.preventDefault();
      open();
    }
  });
}

/* ------------------------------ loading bar ------------------------------- */

function bindLoading() {
  const bar = document.querySelector<HTMLElement>('[data-nav-loading]');
  if (!bar) return;
  if ((window as Window & { __labLoadingBound?: boolean }).__labLoadingBound) return;
  (window as Window & { __labLoadingBound?: boolean }).__labLoadingBound = true;

  const start = () => {
    gsap.killTweensOf(bar);
    gsap.set(bar, { scaleX: 0, opacity: 1, transformOrigin: 'left center' });
    gsap.to(bar, { scaleX: 0.7, duration: 1.4, ease: 'power2.out' });
  };
  const done = () => {
    gsap.killTweensOf(bar);
    gsap.to(bar, {
      scaleX: 1,
      duration: DUR.micro,
      ease: LAB_OUT,
      onComplete: () => gsap.to(bar, { opacity: 0, duration: DUR.ui, ease: LAB_OUT }),
    });
  };

  document.addEventListener('astro:before-preparation', start);
  document.addEventListener('astro:page-load', done);
}

/* --------------------------------- mount ---------------------------------- */

export function mount() {
  const header = document.querySelector<HTMLElement>('[data-site-nav]');
  const nav = document.querySelector<HTMLElement>('[data-nav-links]');
  const first = header?.dataset.navBound !== '1';

  if (header && nav) {
    bindSpy(nav);
    if (first) {
      header.dataset.navBound = '1';
      bindIndicator(nav);
    } else {
      const current = activeLink();
      if (current) moveIndicator(nav, current);
    }
  }

  if (header && first) {
    bindScroll(header);
    const sheet = document.querySelector<HTMLElement>('[data-nav-sheet]');
    const toggle = document.querySelector<HTMLButtonElement>('[data-menu-toggle]');
    if (sheet && toggle) bindSheet(header, sheet, toggle);
  }

  bindSearch();
  bindLoading();

  // A swap replaces the sheet's contents with the new page's copy.
  document.addEventListener(
    'astro:before-swap',
    () => {
      sheetCleanup?.();
      sheetCleanup = null;
      observer?.disconnect();
    },
    { once: true },
  );
}


