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

export default defineConfig({
  integrations: [
    fumadocs({
      components: './src/components/mdx.tsx',
      includeProcessedMarkdown: true,
    }),
  ],
  vite: {
    plugins: [tailwindcss()],
  },
  server: {
    allowedHosts: allowedHosts.length ? allowedHosts : undefined,
  },
});
