import type { ReactNode } from 'react';

type Tone = 'tujuan' | 'jalan' | 'catatan';

const TONES: Record<Tone, { label: string; className: string }> = {
  tujuan: { label: 'Hasil belajar', className: 'border-l-fd-primary' },
  jalan: { label: 'Cara menjalankan', className: 'border-l-fd-border' },
  catatan: { label: 'Catatan', className: 'border-l-fd-border' },
};

/**
 * A quiet callout for lesson metadata. It is deliberately plainer than the
 * Fumadocs `Callout`: lessons repeat it on every page, so it should read as a
 * label, not an alarm.
 */
export function LabCallout({
  tone = 'catatan',
  title,
  children,
}: {
  tone?: Tone;
  title?: string;
  children: ReactNode;
}) {
  const config = TONES[tone];
  return (
    <div
      className={`not-prose my-5 border-l-2 py-1 pl-4 ${config.className}`}
      data-tone={tone}
    >
      <p className="font-mono text-[11px] tracking-wide text-fd-muted-foreground uppercase">
        {title ?? config.label}
      </p>
      <div className="mt-1.5 text-[14px] leading-[1.7]">{children}</div>
    </div>
  );
}
