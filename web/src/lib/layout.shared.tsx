import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';
import { appName, docsRoute, gitConfig, repoUrl } from './shared';
import { ProgressRail } from '@/components/lab/progress';

export function baseOptions(): BaseLayoutProps {
  return {
    nav: {
      title: (
        <span className="flex items-baseline gap-2">
          <span className="text-[15px] font-semibold tracking-tight">{appName}</span>
          <span className="hidden font-mono text-[11px] text-fd-muted-foreground sm:inline">
            docs
          </span>
        </span>
      ),
      url: '/',
    },
    githubUrl: repoUrl,
    links: [
      { text: 'Fase', url: `${docsRoute}/fase` },
      { text: 'Jalur belajar', url: `${docsRoute}/jalur` },
      { text: 'Latihan', url: `${docsRoute}/latihan` },
      { text: 'Proyek', url: `${docsRoute}/proyek` },
    ],
    themeSwitch: { enabled: true },
    searchToggle: { enabled: true },
  };
}

/** Sidebar footer: a compact progress rail for the lessons marked as done. */
export const sidebarFooter = <ProgressRail />;

export const repoCoordinates = gitConfig;
