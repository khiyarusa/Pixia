#!/usr/bin/env node
// Builds release/manifest.json + release/checksums.sha256 for the real files
// uploaded to the GitHub v1.0.0 release. Usage:
//   node scripts/release_manifest.mjs <file> [<file> ...]
// Writes manifest.json listing signed:false + sha256/bytes of each input and
// checksums.sha256 covering every release asset (inputs + manifest.json).
import { createHash } from 'node:crypto';
import { basename, join } from 'node:path';
import { readFileSync, statSync, writeFileSync } from 'node:fs';

const root = process.cwd();
const outDir = join(root, 'release');
const inputs = process.argv.slice(2);
if (inputs.length === 0) {
  console.error('usage: node scripts/release_manifest.mjs <release asset file> ...');
  process.exit(1);
}
const sha256 = (file) => createHash('sha256').update(readFileSync(file)).digest('hex');
const files = inputs
  .map((file) => ({ path: basename(file), sha256: sha256(file), bytes: statSync(file).size }))
  .sort((a, b) => a.path.localeCompare(b.path));

const manifest = {
  name: 'Pixia',
  version: '1.0.0',
  signed: false,
  note:
    'Unsigned release artifacts; signing keys are never stored in the repository. ' +
    'HTML5 bundle is standalone and offline; desktop artifact is an unsigned Tauri wrapper bundle (not a compiled installer).',
  generatedAt: new Date().toISOString(),
  files,
};
const manifestPath = join(outDir, 'manifest.json');
writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');

const checksumFiles = [...files.map((f) => ({ path: f.path, sha256: f.sha256 })), {
  path: 'manifest.json',
  sha256: sha256(manifestPath),
}].sort((a, b) => a.path.localeCompare(b.path));
const lines = checksumFiles.map((f) => `${f.sha256}  ${f.path}`);
writeFileSync(join(outDir, 'checksums.sha256'), lines.join('\n') + '\n');
console.log(`release manifest: ${files.length} real assets, signed=false, checksums cover ${checksumFiles.length} files`);
