#!/usr/bin/env node
// Builds release/checksums.sha256 + release/manifest.json with signed:false.
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
const root = process.cwd();
const files = [];
function walk(dir) {
  for (const name of readdirSync(dir)) {
    if (name === 'checksums.sha256' || name === 'manifest.json') continue;
    const p = join(dir, name);
    if (statSync(p).isDirectory()) walk(p); else files.push(p);
  }
}
walk(join(root, 'release'));
files.sort();
const lines = files.map((p) => {
  const hash = createHash('sha256').update(readFileSync(p)).digest('hex');
  return `${hash}  ${relative(join(root, 'release'), p)}`;
});
writeFileSync(join(root, 'release/checksums.sha256'), lines.join('\n') + '\n');
const manifest = {
  name: 'Pixia', version: '1.0.0', signed: false,
  note: 'Unsigned builds; verify checksums manually before running.',
  generatedAt: new Date().toISOString(),
  files: files.map((p, i) => ({ path: relative(join(root, 'release'), p), sha256: lines[i].split('  ')[0], bytes: statSync(p).size })),
};
writeFileSync(join(root, 'release/manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
console.log(`release manifest: ${files.length} files, signed=false`);
