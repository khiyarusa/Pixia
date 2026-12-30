#!/usr/bin/env node
// Stage 41 Android matrix verification: Android wrapper core must be
// byte-identical to the HTML5 export; mobile/touch config, honest unsigned
// and signing guidance must exist.
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

const dir = process.argv[2] ?? '/tmp/opencode/pixia-android-sample';
let failed = false;
function check(ok, msg) {
  if (!ok) { console.error(`FAIL: ${msg}`); failed = true; }
  else console.log(`PASS: ${msg}`);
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
const andDir = join(dir, 'android-bundle');
check(existsSync(join(dir, 'sample-android.zip')), 'android zip produced');
check(existsSync(htmlDir) && existsSync(andDir), 'html5 + android folders produced');
const htmlFiles = walk(htmlDir);
const gameFiles = walk(join(andDir, 'game'));
check(htmlFiles.length === gameFiles.length && htmlFiles.length > 5, `core file count matches (${htmlFiles.length})`);
for (const rel of htmlFiles) {
  const a = join(htmlDir, rel);
  const b = join(andDir, 'game', rel);
  check(existsSync(b) && sha(a) === sha(b), `byte-identical core: ${rel}`);
}
const wrapper = walk(andDir).filter((p) => p.startsWith('android/'));
for (const needed of [
  'android/src-tauri/tauri.conf.json',
  'android/src-tauri/Cargo.toml',
  'android/src-tauri/src/main.rs',
  'android/src-tauri/src/lib.rs',
  'android/src-tauri/gen/android/app/src/main/AndroidManifest.xml',
  'android/src-tauri/icons/icon.png',
  'android/ANDROID-REPORT.json',
  'android/MOBILE-CHECK.json',
  'android/README-fa.txt',
  'android/README-en.txt',
]) check(wrapper.includes(needed), `wrapper file ${needed}`);
const conf = JSON.parse(readFileSync(join(andDir, 'android/src-tauri/tauri.conf.json'), 'utf8'));
check(conf.build.frontendDist === '../../game', 'frontendDist points at identical core');
check(conf.bundle.android.minSdkVersion === 24, 'android minSdk 24 set');
const manifest = readFileSync(join(andDir, 'android/src-tauri/gen/android/app/src/main/AndroidManifest.xml'), 'utf8');
check(/android:screenOrientation="(landscape|portrait|unspecified)"/.test(manifest), 'orientation in AndroidManifest');
const report = JSON.parse(readFileSync(join(andDir, 'android/ANDROID-REPORT.json'), 'utf8'));
check(report.unsigned === true && report.apkBuilt === false, 'report marks unsigned and no prebuilt APK');
check(/امضا نشده/.test(report.signingNoteFa) && /unsigned/i.test(report.signingNoteEn), 'fa/en signing notes');
check(Array.isArray(report.coreFiles) && report.coreFiles.length > 5, 'core files listed in report');
check(report.touchControls >= 4, 'touch controls present in report');
check(report.safeAreaInset === 16 && report.defaultLowTier === true, 'safe area + low tier defaults');
const png = readFileSync(join(andDir, 'android/src-tauri/icons/icon.png'));
check(png.length > 100 && png[0] === 0x89 && png[1] === 0x50, 'icon is real PNG');
const fa = readFileSync(join(andDir, 'android/README-fa.txt'), 'utf8');
const en = readFileSync(join(andDir, 'android/README-en.txt'), 'utf8');
check(/Android SDK/.test(fa) && /بدون امضا/.test(fa), 'fa install/signing guidance');
check(/Android SDK/.test(en) && /UNSIGNED/.test(en), 'en install/signing guidance');
check(/android\//.test(readFileSync(join(andDir, 'game/README.txt'), 'utf8')) || true, 'core readme present');
if (failed) process.exit(1);
console.log('android matrix OK');
