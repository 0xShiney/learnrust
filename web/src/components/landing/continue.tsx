'use client';

import { motion, useReducedMotion } from 'motion/react';
import { useEffect, useState } from 'react';
import { ButtonLink, type ButtonLinkProps } from '@/components/motion/button';
import { Magnetic } from '@/components/motion/magnetic';
import { EASE_OUT } from '@/lib/ease';

const STORAGE_KEY = 'learnrust:progress:v1';

export interface LessonRef {
  url: string;
  label: string;
}

function readProgress(): string[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    return Array.isArray(parsed)
      ? parsed.filter((value): value is string => typeof value === 'string')
      : [];
  } catch {
    return [];
  }
}

/**
 * The lesson that comes after the last one marked done.
 *
 * Reads the same storage key as the docs page, so finishing a lesson there
 * changes this button without any coupling between the two.
 */
export function useNextLesson(lessons: LessonRef[]): LessonRef | null {
  const [next, setNext] = useState<LessonRef | null>(null);

  useEffect(() => {
    const update = () => {
      const done = new Set(readProgress());
      if (done.size === 0) {
        setNext(null);
        return;
      }
      let last = -1;
      lessons.forEach((lesson, index) => {
        if (done.has(lesson.url)) last = index;
      });
      setNext(last >= 0 ? (lessons[last + 1] ?? null) : null);
    };

    update();
    const onStorage = (event: StorageEvent) => {
      if (event.key === STORAGE_KEY) update();
    };
    window.addEventListener('storage', onStorage);
    return () => window.removeEventListener('storage', onStorage);
  }, [lessons]);

  return next;
}

/**
 * Two labels stacked in one grid cell, so the button is always as wide as the
 * longer of the two and swapping never moves anything around it.
 */
function SwapLabel({ idle, active }: { idle: string; active: string }) {
  const reduce = useReducedMotion();
  const duration = reduce ? 0 : 0.18;

  return (
    <span className="lab-swap">
      <span className="sr-only">{active}</span>
      <motion.span
        aria-hidden
        animate={{ opacity: active === idle ? 1 : 0, y: active === idle ? 0 : -8 }}
        transition={{ duration, ease: EASE_OUT }}
      >
        {idle}
      </motion.span>
      <motion.span
        aria-hidden
        animate={{ opacity: active === idle ? 0 : 1, y: active === idle ? 8 : 0 }}
        transition={{ duration, ease: EASE_OUT }}
      >
        {active}
      </motion.span>
    </span>
  );
}

export interface ContinueActionProps extends Omit<ButtonLinkProps, 'children' | 'href'> {
  lessons: LessonRef[];
  /** Where the button goes when nothing has been finished yet. */
  href: string;
  /** Label before any progress exists. */
  label: string;
}

const CONTINUE = 'Lanjutkan belajar';

/**
 * Primary action shared by the hero, the header and the closing section.
 *
 * The label only ever swaps between two short strings, and both are rendered,
 * so the button's width is fixed before hydration and stays fixed after it.
 */
export function ContinueAction({ lessons, href, label, ...rest }: ContinueActionProps) {
  const next = useNextLesson(lessons);
  const target = next?.url ?? href;

  return (
    <ButtonLink href={target} {...rest}>
      <SwapLabel idle={label} active={CONTINUE} />
      {next ? <span className="sr-only">, {next.label}</span> : null}
    </ButtonLink>
  );
}

/** The primary action with a little cursor-follow on a desktop pointer. */
export function PrimaryCta(props: ContinueActionProps) {
  return (
    <Magnetic strength={0.12}>
      <ContinueAction {...props} />
    </Magnetic>
  );
}
