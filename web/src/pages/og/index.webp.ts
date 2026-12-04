import type { APIRoute } from 'astro';
import { generateOGImage } from 'fumadocs-ui/og/takumi';
import { getStats } from '@/lib/lab-data';

export const prerender = true;

/**
 * Social card for the landing page, generated with the same pipeline as the
 * per-page docs images so both look like they came from the same site.
 */
export const GET: APIRoute = () => {
  const stats = getStats();
  return generateOGImage({
    title: 'Belajar Rust dari nol',
    description: `${stats.phases} fase, ${stats.examples} contoh yang dikompilasi, ${stats.exercises} latihan, ${stats.projects} proyek. Penjelasan bahasa Indonesia.`,
    site: 'LearnRust',
    format: 'webp',
  });
};
