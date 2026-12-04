import type { LessonRef } from '@/components/landing/continue';
import { PrimaryCta } from '@/components/landing/continue';
import { ButtonLink } from '@/components/motion/button';

export function HeroActions({
  docsUrl,
  repoUrl,
  lessons,
}: {
  docsUrl: string;
  repoUrl: string;
  lessons: LessonRef[];
}) {
  return (
    <div className="flex flex-wrap items-center gap-2.5">
      <PrimaryCta
        lessons={lessons}
        href={docsUrl}
        label="Mulai dari fase 00"
        size="lg"
        className="!rounded-lg"
      />
      <ButtonLink
        href={repoUrl}
        variant="secondary"
        size="lg"
        className="!rounded-lg"
        rel="noopener"
        target="_blank"
      >
        Repo di GitHub
      </ButtonLink>
    </div>
  );
}
