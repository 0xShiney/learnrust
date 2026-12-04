import type { APIRoute } from 'astro';
import { createFromSource } from 'fumadocs-core/search/server';
import { source } from '@/lib/source';

// No `language` option: the indexer defaults to a `multilingual` tokenizer,
// which handles Indonesian without stemming it as English. Setting
// `language: 'english'` here would have been worse for this content.
const server = createFromSource(source);

export const GET: APIRoute = () => server.staticGET();
