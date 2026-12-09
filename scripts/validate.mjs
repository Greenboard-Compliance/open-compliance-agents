import fs from 'node:fs';
import path from 'node:path';

const ROOT = path.resolve(import.meta.dirname, '..');
const AGENTS_DIR = path.join(ROOT, 'agents');

const REQUIRED_FIELDS = ['title', 'slug', 'category', 'summary', 'version', 'license', 'updated'];
const REQUIRED_SECTIONS = ['what it does', 'before you start', 'how it works', 'prompt', 'faq'];
const SLUG_RE = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const DATE_RE = /^\d{4}-\d{2}-\d{2}$/;

const FORBIDDEN_PATTERNS = [
  /placeholder copy/i,
  /greenboardgo/i
];

function unquote(v) {
  return v.replace(/^(['"])(.*)\1$/, '$2');
}

function parseFrontmatter(source) {
  const text = source.replace(/^﻿/, '').replace(/\r\n/g, '\n');
  const match = /^---\n([\s\S]*?)\n---\n?/.exec(text);
  if (!match) return { data: {}, body: text };
  const data = {};
  let listKey = null;
  for (const line of match[1].split('\n')) {
    if (!line.trim() || line.trim().startsWith('#')) continue;
    const item = /^\s+-\s+(.*)$/.exec(line);
    if (item && listKey) {
      data[listKey].push(unquote(item[1].trim()));
      continue;
    }
    const pair = /^([A-Za-z_][\w-]*):(?:\s+(.*))?$/.exec(line);
    if (!pair) continue;
    const [, key, value] = pair;
    if (value === undefined || value.trim() === '') {
      data[key] = [];
      listKey = key;
    } else {
      const trimmed = value.trim();
      if (trimmed === 'true') data[key] = true;
      else if (trimmed === 'false') data[key] = false;
      else if (trimmed.startsWith('[') && trimmed.endsWith(']')) {
        const inner = trimmed.slice(1, -1).trim();
        data[key] = inner ? inner.split(',').map((s) => unquote(s.trim())).filter(Boolean) : [];
      } else {
        data[key] = unquote(trimmed);
      }
      listKey = null;
    }
  }
  return { data, body: text.slice(match[0].length) };
}

function splitSections(body, level = 2) {
  const marker = `${'#'.repeat(level)} `;
  const sections = [];
  let current = null;
  let fenced = false;
  for (const line of body.split('\n')) {
    if (line.trimStart().startsWith('```')) fenced = !fenced;
    if (!fenced && line.startsWith(marker)) {
      if (current) sections.push({ heading: current.heading, content: current.lines.join('\n').trim() });
      current = { heading: line.slice(marker.length).trim(), lines: [] };
      continue;
    }
    current?.lines.push(line);
  }
  if (current) sections.push({ heading: current.heading, content: current.lines.join('\n').trim() });
  return sections;
}

const files = fs.readdirSync(AGENTS_DIR).filter((f) => f.endsWith('.md')).sort();
if (!files.length) {
  console.error('No agent markdown files found in agents/');
  process.exit(1);
}

const slugs = new Set();
const errors = [];

for (const file of files) {
  const raw = fs.readFileSync(path.join(AGENTS_DIR, file), 'utf8');
  const { data, body } = parseFrontmatter(raw);
  const fileErrors = [];

  for (const field of REQUIRED_FIELDS) {
    if (typeof data[field] !== 'string' || !data[field].trim()) {
      fileErrors.push(`missing "${field}"`);
    }
  }

  if (typeof data.slug === 'string') {
    if (!SLUG_RE.test(data.slug)) fileErrors.push(`invalid slug "${data.slug}"`);
    if (`${data.slug}.md` !== file) fileErrors.push(`filename "${file}" does not match slug "${data.slug}"`);
    if (slugs.has(data.slug)) fileErrors.push(`duplicate slug "${data.slug}"`);
    slugs.add(data.slug);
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
  } else {
    if (/\bgreenboard\b/i.test(promptBlock[1])) {
      fileErrors.push('portable prompt inside "## Prompt" must not reference Greenboard');
    }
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

if (errors.length) {
  console.error(`Validation failed (${errors.length} file(s)):\n` + errors.map((e) => `  - ${e}`).join('\n'));
  process.exit(1);
}

console.log(`Validated ${files.length} agent files cleanly.`);
