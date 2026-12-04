import { ButtonLink } from '@/components/motion/button';

export function HeroActions({ docsUrl, repoUrl }: { docsUrl: string; repoUrl: string }) {
  return (
    <div className="flex flex-wrap items-center gap-2.5">
      <ButtonLink href={docsUrl} variant="primary" size="lg" className="!rounded-lg">
        Mulai dari fase 00
      </ButtonLink>
      <ButtonLink href={repoUrl} variant="secondary" size="lg" className="!rounded-lg">
        Repo di GitHub
      </ButtonLink>
    </div>
  );
}
