// @ts-check
import { defineConfig } from 'astro/config';
import tailwindcss from '@tailwindcss/vite';
import fumadocs from '@fumadocs/astro';

/**
 * Extra Host headers the dev server should accept (comma separated). Cloud
 * preview proxies need their own hostname; without one, only localhost works.
 */
const allowedHosts = (process.env.PREVIEW_ALLOWED_HOSTS ?? '')
  .split(',')
  .map((host) => host.trim())
  .filter(Boolean);

/**
 * Deployment origin, used for canonical URLs and absolute `og:image` links.
 * Unset during local development, so those tags fall back to relative paths.
 */
const site = process.env.SITE_URL?.trim() || undefined;

export default defineConfig({
  site,
  integrations: [
    fumadocs({
      components: './src/components/mdx.tsx',
      includeProcessedMarkdown: true,
    }),
  ],
  // Hovering a docs link is the most common way out of the landing page; the
  // page is already built static, so prefetching it costs one request.
  prefetch: {
    defaultStrategy: 'hover',
    prefetchAll: true,
  },
  vite: {
    plugins: [tailwindcss()],
  },
  server: {
    allowedHosts: allowedHosts.length ? allowedHosts : undefined,
  },
});
