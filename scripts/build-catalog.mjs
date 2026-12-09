import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  CATEGORY_DEFINITIONS,
  CATEGORY_SLUG_BY_LABEL,
  VALID_CADENCES,
  loadAgentFiles,
} from './schema.mjs';

const ROOT = path.resolve(import.meta.dirname, '..');
const AGENTS_DIR = path.join(ROOT, 'agents');
const CATALOG_PATH = path.join(ROOT, 'catalog.json');

export function buildCatalogObject() {
  const files = loadAgentFiles(AGENTS_DIR);
  const agents = files.map(({ data, prompt }) => ({
    slug: data.slug,
    title: data.title,
    category: data.category,
    categorySlug: CATEGORY_SLUG_BY_LABEL.get(data.category) ?? null,
    summary: data.summary,
    cadence: data.cadence,
    inputs: Array.isArray(data.inputs) ? data.inputs : [],
    outputs: Array.isArray(data.outputs) ? data.outputs : [],
    integrations: Array.isArray(data.integrations) ? data.integrations : [],
    tags: Array.isArray(data.tags) ? data.tags : [],
    featured: Boolean(data.featured),
    version: data.version,
    license: data.license,
    updated: data.updated,
    status: data.status ?? 'published',
    guardrails: data.guardrails ?? '',
    sourceUrl: `https://www.greenboard.com/agents/${data.slug}`,
    prompt,
  }));

  return {
    schemaVersion: 1,
    count: agents.length,
    categories: CATEGORY_DEFINITIONS,
    cadences: VALID_CADENCES,
    agents,
  };
}

export function serializeCatalog() {
  return `${JSON.stringify(buildCatalogObject(), null, 2)}\n`;
}

const isMain =
  process.argv[1] !== undefined &&
  fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url));

if (isMain) {
  const output = serializeCatalog();
  fs.writeFileSync(CATALOG_PATH, output, 'utf8');
  console.log(`Wrote ${CATALOG_PATH}`);
}
