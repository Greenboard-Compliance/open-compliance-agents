import fs from 'node:fs';
import path from 'node:path';

export const CATEGORY_DEFINITIONS = [
  { slug: 'marketing_review', label: 'Marketing Review' },
  { slug: 'recordkeeping', label: 'Recordkeeping' },
  { slug: 'trade_compliance', label: 'Trade Compliance' },
  { slug: 'policy_testing', label: 'Policy Testing' },
  { slug: 'regulatory_filings', label: 'Regulatory Filings' },
  { slug: 'employee_monitoring', label: 'Employee Monitoring' },
  { slug: 'gifts_and_hospitality', label: 'Gifts & Hospitality' },
  { slug: 'conflicts_of_interest', label: 'Conflicts of Interest' },
  { slug: 'vendor_risk', label: 'Vendor Risk' },
  { slug: 'client_due_diligence', label: 'Client Due Diligence' },
  { slug: 'aml_monitoring', label: 'AML Monitoring' },
  { slug: 'data_analysis', label: 'Data Analysis' },
];

export const CATEGORY_SLUG_BY_LABEL = new Map(
  CATEGORY_DEFINITIONS.map(({ label, slug }) => [label, slug])
);

export const VALID_CATEGORIES = new Set(CATEGORY_DEFINITIONS.map(({ label }) => label));

export const VALID_CADENCES = [
  'Daily',
  'Weekly',
  'Monthly',
  'Monthly or quarterly',
  'Quarterly',
  'Annually',
  'On demand',
  'On request',
  'On event',
  'On submission',
  'On submission + weekly',
  'Per request',
  'Per vendor',
  'Real time',
];

export const VALID_CADENCE_SET = new Set(VALID_CADENCES);

export const TITLE_MAX_LENGTH = 60;
export const SUMMARY_MIN_LENGTH = 100;
export const SUMMARY_MAX_LENGTH = 450;

function unquote(value) {
  const trimmed = value.trim();
  if (trimmed.startsWith('"') && trimmed.endsWith('"')) {
    return trimmed.slice(1, -1).replace(/\\"/g, '"').replace(/\\\\/g, '\\');
  }
  if (trimmed.startsWith("'") && trimmed.endsWith("'")) {
    return trimmed.slice(1, -1).replace(/''/g, "'");
  }
  return trimmed;
}

export function parseFrontmatter(source) {
  const text = source.replace(/^﻿/, '').replace(/\r\n/g, '\n');
  const match = /^---\n([\s\S]*?)\n---\n?/.exec(text);
  if (!match) return { data: {}, body: text };
  const data = {};
  let listKey = null;
  for (const line of match[1].split('\n')) {
    if (!line.trim() || line.trim().startsWith('#')) continue;
    const item = /^\s+-\s+(.*)$/.exec(line);
    if (item && listKey) {
      data[listKey].push(unquote(item[1]));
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
        data[key] = inner ? inner.split(',').map((s) => unquote(s)).filter(Boolean) : [];
      } else {
        data[key] = unquote(trimmed);
      }
      listKey = null;
    }
  }
  return { data, body: text.slice(match[0].length) };
}

export function splitSections(body, level = 2) {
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

export function extractPrompt(body) {
  const sections = new Map(splitSections(body).map((s) => [s.heading.toLowerCase(), s.content]));
  const match = /```[\w-]*\n([\s\S]*?)\n```/.exec(sections.get('prompt') ?? '');
  return match ? match[1].trim() : '';
}

export function loadAgentFiles(agentsDir) {
  return fs
    .readdirSync(agentsDir)
    .filter((file) => file.endsWith('.md'))
    .sort()
    .map((file) => {
      const raw = fs.readFileSync(path.join(agentsDir, file), 'utf8');
      const { data, body } = parseFrontmatter(raw);
      return { file, raw, data, body, prompt: extractPrompt(body) };
    });
}
