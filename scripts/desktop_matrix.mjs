#!/usr/bin/env node
// Stage 40 desktop matrix verification: desktop wrapper core files must be
// byte-identical to the HTML5 export; wrapper config/icons/unsigned labels must exist.
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

const dir = process.argv[2] ?? '/tmp/opencode/pixia-desktop-sample';
let failed = false;
function check(ok, msg) {
  if (!ok) {
    console.error(`FAIL: ${msg}`);
    failed = true;
  } else {
    console.log(`PASS: ${msg}`);
  }
}
function walk(root, prefix = '') {
  const out = [];
  for (const name of readdirSync(join(root, prefix))) {
    const rel = prefix ? `${prefix}/${name}` : name;
    if (statSync(join(root, rel)).isDirectory()) out.push(...walk(root, rel));
    else out.push(rel);
  }
  return out.sort();
}
const sha = (p) => createHash('sha256').update(readFileSync(p)).digest('hex');
const htmlDir = join(dir, 'html5-core');
const deskDir = join(dir, 'desktop-bundle');
check(existsSync(join(dir, 'sample-desktop.zip')), 'desktop zip produced');
check(existsSync(htmlDir) && existsSync(deskDir), 'html5 + desktop folders produced');
const htmlFiles = walk(htmlDir);
const gameFiles = walk(join(deskDir, 'game'));
check(htmlFiles.length === gameFiles.length && htmlFiles.length > 5, `core file count matches (${htmlFiles.length})`);
for (const rel of htmlFiles) {
  const a = join(htmlDir, rel);
  const b = join(deskDir, 'game', rel);
  check(existsSync(b) && sha(a) === sha(b), `byte-identical core: ${rel}`);
}
const wrapper = walk(deskDir).filter((p) => p.startsWith('desktop/'));
check(wrapper.includes('desktop/src-tauri/tauri.conf.json'), 'tauri.conf.json present');
check(wrapper.includes('desktop/src-tauri/Cargo.toml'), 'Cargo.toml present');
check(wrapper.includes('desktop/src-tauri/src/main.rs'), 'main.rs present');
check(wrapper.includes('desktop/src-tauri/icons/icon.png'), 'generated icon present');
check(wrapper.includes('desktop/DESKTOP-REPORT.json'), 'desktop report present');
const conf = JSON.parse(readFileSync(join(deskDir, 'desktop/src-tauri/tauri.conf.json'), 'utf8'));
check(conf.app.windows[0].width === 960 && conf.app.windows[0].height === 540, 'window size set');
check(conf.app.windows[0].create === false, 'window built in Rust with save preload');
check(conf.build.frontendDist === '../../game', 'frontendDist points at identical core');
const report = JSON.parse(readFileSync(join(deskDir, 'desktop/DESKTOP-REPORT.json'), 'utf8'));
check(report.unsigned === true, 'json report marks unsigned');
check(/امضا نشده/.test(report.signingNoteFa) && /unsigned/i.test(report.signingNoteEn), 'fa/en unsigned notes');
const mainRs = readFileSync(join(deskDir, 'desktop/src-tauri/src/main.rs'), 'utf8');
check(/app_data_dir/.test(mainRs) && /__PIXIA_DESKTOP_SAVES__/.test(mainRs), 'desktop saves use OS app-data');
check(/fullscreen\(/.test(mainRs), 'main.rs applies fullscreen setting');
const png = readFileSync(join(deskDir, 'desktop/src-tauri/icons/icon.png'));
check(png.length > 100 && png[0] === 0x89 && png[1] === 0x50, 'icon is real PNG');
if (failed) process.exit(1);
console.log('desktop matrix OK');
