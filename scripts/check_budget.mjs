#!/usr/bin/env node
// Frontend bundle budget gate (docs/10-performance-weak-pc.md).
// Prints a size report and fails if the built frontend exceeds its budget.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { gzipSync } from 'node:zlib';

const dist = join(process.cwd(), 'dist');
const LIMITS = {
  jsGzip: 120 * 1024, // runtime shell budget: JS <= 120 KB gzip
  cssGzip: 40 * 1024,
  total: 6 * 1024 * 1024, // template game total download <= 6 MB
};

function walk(dir) {
  const out = [];
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    const st = statSync(p);
    if (st.isDirectory()) out.push(...walk(p));
    else out.push(p);
  }
  return out;
}

let files;
try {
  files = walk(dist);
} catch {
  console.error('dist/ missing — run `npm run build` first.');
  process.exit(1);
}

let jsRaw = 0;
let jsGzip = 0;
let cssRaw = 0;
let cssGzip = 0;
let total = 0;
const rows = [];

for (const file of files) {
  const raw = readFileSync(file);
  const gz = gzipSync(raw, { level: 9 }).length;
  total += raw.length;
  const rel = relative(dist, file);
  const kind = file.endsWith('.js')
    ? 'js'
    : file.endsWith('.css')
      ? 'css'
      : 'asset';
  if (kind === 'js') {
    jsRaw += raw.length;
    jsGzip += gz;
  } else if (kind === 'css') {
    cssRaw += raw.length;
    cssGzip += gz;
  }
  rows.push({ rel, kind, raw: raw.length, gz });
}

rows.sort((a, b) => b.raw - a.raw);
console.log('Pixia bundle report (docs/10 budgets)');
console.log('file'.padEnd(42), 'raw'.padStart(10), 'gzip'.padStart(10));
for (const row of rows) {
  console.log(
    row.rel.padEnd(42),
    `${(row.raw / 1024).toFixed(1)} KB`.padStart(10),
    `${(row.gz / 1024).toFixed(1)} KB`.padStart(10),
  );
}
console.log('-'.repeat(64));
console.log(
  `JS  raw ${(jsRaw / 1024).toFixed(1)} KB / gzip ${(jsGzip / 1024).toFixed(1)} KB (budget ${(LIMITS.jsGzip / 1024).toFixed(0)} KB gzip)`,
);
console.log(
  `CSS raw ${(cssRaw / 1024).toFixed(1)} KB / gzip ${(cssGzip / 1024).toFixed(1)} KB (budget ${(LIMITS.cssGzip / 1024).toFixed(0)} KB gzip)`,
);
console.log(
  `Total dist ${(total / 1024 / 1024).toFixed(2)} MB (budget ${(LIMITS.total / 1024 / 1024).toFixed(0)} MB)`,
);

let failed = false;
if (jsGzip > LIMITS.jsGzip) {
  console.error(`BUDGET FAIL: JS gzip ${jsGzip} > ${LIMITS.jsGzip}`);
  failed = true;
}
if (cssGzip > LIMITS.cssGzip) {
  console.error(`BUDGET FAIL: CSS gzip ${cssGzip} > ${LIMITS.cssGzip}`);
  failed = true;
}
if (total > LIMITS.total) {
  console.error(`BUDGET FAIL: total ${total} > ${LIMITS.total}`);
  failed = true;
}
if (failed) process.exit(1);
console.log('Budget check OK');
