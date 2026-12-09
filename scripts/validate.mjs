import fs from 'node:fs';
import path from 'node:path';
import { serializeCatalog } from './build-catalog.mjs';
import {
  SUMMARY_MAX_LENGTH,
  SUMMARY_MIN_LENGTH,
  TITLE_MAX_LENGTH,
  VALID_CADENCE_SET,
  VALID_CATEGORIES,
  loadAgentFiles,
  splitSections,
} from './schema.mjs';

const ROOT = path.resolve(import.meta.dirname, '..');
const AGENTS_DIR = path.join(ROOT, 'agents');
const CATALOG_PATH = path.join(ROOT, 'catalog.json');

const REQUIRED_STRING_FIELDS = ['title', 'slug', 'category', 'summary', 'cadence', 'version', 'license', 'updated'];
const REQUIRED_SECTIONS = ['what it does', 'before you start', 'how it works', 'prompt', 'faq'];
const SLUG_RE = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const DATE_RE = /^\d{4}-\d{2}-\d{2}$/;

const FORBIDDEN_PATTERNS = [
  /placeholder copy/i,
  /greenboardgo/i,
];

const CADENCE_LEAD_RE = /^(?:daily|weekly|monthly|quarterly|annual|annually|event-driven|real-time|on-request|submission-triggered)\s+(?:or\s+\S+\s+)?agent\b/i;

const entries = loadAgentFiles(AGENTS_DIR);
if (!entries.length) {
  console.error('No agent markdown files found in agents/');
  process.exit(1);
}

const slugs = new Set();
const errors = [];

for (const { file, raw, data, body } of entries) {
  const fileErrors = [];

  for (const field of REQUIRED_STRING_FIELDS) {
    if (typeof data[field] !== 'string' || !data[field].trim()) {
      fileErrors.push(`missing "${field}"`);
    }
  }

  if (typeof data.title === 'string' && data.title.length > TITLE_MAX_LENGTH) {
    fileErrors.push(`title exceeds ${TITLE_MAX_LENGTH} chars (${data.title.length})`);
  }

  if (typeof data.slug === 'string') {
    if (!SLUG_RE.test(data.slug)) fileErrors.push(`invalid slug "${data.slug}"`);
    if (`${data.slug}.md` !== file) fileErrors.push(`filename "${file}" does not match slug "${data.slug}"`);
    if (slugs.has(data.slug)) fileErrors.push(`duplicate slug "${data.slug}"`);
    slugs.add(data.slug);
  }

  if (typeof data.category === 'string' && !VALID_CATEGORIES.has(data.category)) {
    fileErrors.push(`invalid category "${data.category}"`);
  }

  if (typeof data.cadence === 'string' && !VALID_CADENCE_SET.has(data.cadence)) {
    fileErrors.push(`invalid cadence "${data.cadence}"`);
  }

  if (typeof data.summary === 'string') {
    if (data.summary.length < SUMMARY_MIN_LENGTH) {
      fileErrors.push(`summary too short (${data.summary.length} < ${SUMMARY_MIN_LENGTH} chars)`);
    }
    if (data.summary.length > SUMMARY_MAX_LENGTH) {
      fileErrors.push(`summary too long (${data.summary.length} > ${SUMMARY_MAX_LENGTH} chars)`);
    }
    if (CADENCE_LEAD_RE.test(data.summary)) {
      fileErrors.push('summary must describe the check directly without leading cadence/event boilerplate');
    }
    if (/\b(?:upload files?|mcp)\b/i.test(data.summary)) {
      fileErrors.push('summary must stay tool-agnostic (do not mention file uploads or MCP)');
    }
  }

  if (typeof data.updated === 'string' && !DATE_RE.test(data.updated)) {
    fileErrors.push(`updated "${data.updated}" must be YYYY-MM-DD`);
  }

  const sections = new Map(splitSections(body).map((s) => [s.heading.toLowerCase(), s.content]));
  for (const req of REQUIRED_SECTIONS) {
    if (!sections.get(req)) fileErrors.push(`missing "## ${req}" section`);
  }

  const promptBlock = /```[\w-]*\n([\s\S]*?)\n```/.exec(sections.get('prompt') ?? '');
  if (!promptBlock || !promptBlock[1].trim()) {
    fileErrors.push('missing fenced code block inside "## Prompt"');
  } else if (/\bgreenboard\b/i.test(promptBlock[1])) {
    fileErrors.push('portable prompt inside "## Prompt" must not reference Greenboard');
  }

  const faqs = splitSections(sections.get('faq') ?? '', 3);
  if (!faqs.length) fileErrors.push('missing ### questions inside "## FAQ"');

  for (const pattern of FORBIDDEN_PATTERNS) {
    if (pattern.test(raw)) {
      fileErrors.push(`forbidden internal/placeholder pattern matched: ${pattern}`);
    }
  }

  if (fileErrors.length) {
    errors.push(`${file}: ${fileErrors.join('; ')}`);
  }
}

if (fs.existsSync(CATALOG_PATH)) {
  const actual = fs.readFileSync(CATALOG_PATH, 'utf8');
  const expected = serializeCatalog();
  if (actual !== expected) {
    errors.push('catalog.json is out of date — run "npm run build:catalog"');
  }
} else {
  errors.push('catalog.json is missing — run "npm run build:catalog"');
}

if (errors.length) {
  console.error(`Validation failed (${errors.length} issue(s)):\n` + errors.map((e) => `  - ${e}`).join('\n'));
  process.exit(1);
}

console.log(`Validated ${entries.length} agent files and catalog.json cleanly.`);
