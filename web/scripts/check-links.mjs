#!/usr/bin/env bun
/**
 * Fail the build if an internal link points at a page that was not generated.
 *
 * Run after `bun run build`: bun run links:check
 */
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const WEB = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const DIST = join(WEB, 'dist');

if (!existsSync(DIST)) {
  console.error('dist/ belum ada. Jalankan `bun run build` lebih dulu.');
  process.exit(1);
}

const SKIP = /^\/(api|og)\//;
const ASSET = /\.[a-z0-9]{2,5}$/i;

function htmlFiles(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return htmlFiles(path);
    return entry.name.endsWith('.html') ? [path] : [];
  });
}

function resolves(url) {
  const clean = url.split('#')[0].split('?')[0];
  if (!clean || clean === '/') return true;
  if (SKIP.test(clean)) return true;
  const path = join(DIST, clean);
  if (ASSET.test(clean)) return existsSync(path);
  return existsSync(path) || existsSync(join(path, 'index.html')) || existsSync(`${path}.html`);
}

const broken = [];
const files = htmlFiles(DIST);

for (const file of files) {
  const html = readFileSync(file, 'utf8');
  const page = `/${file.slice(DIST.length + 1).replace(/index\.html$/, '')}`;
  for (const match of html.matchAll(/href="(\/[^"]*)"/g)) {
    const url = match[1];
    if (!resolves(url)) broken.push(`${page} -> ${url}`);
  }
}

const unique = [...new Set(broken)];

if (unique.length) {
  console.error(`Tautan internal rusak: ${unique.length}`);
  for (const item of unique.slice(0, 40)) console.error(`  ${item}`);
  process.exit(1);
}

console.log(`Tautan internal ok: ${files.length} halaman diperiksa.`);
