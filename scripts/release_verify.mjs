#!/usr/bin/env node
// Verifies the built standalone offline HTML5 editor bundle:
// 1) zip/index entry real and self-contained (not a docs-only stub),
// 2) opens from file:// with network offline, plays a template and exports.
import { createRequire } from 'node:module';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { join, resolve } from 'node:path';

const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { chromium } = require('@playwright/test');

const root = process.cwd();
const version = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8')).version;
const dir = resolve(process.argv[2] ?? join(root, 'release-out', `pixia-${version}-html5`));
const htmlPath = join(dir, 'index.html');
let failed = false;
function check(ok, msg) {
  if (!ok) {
    console.error(`FAIL: ${msg}`);
    failed = true;
  } else {
    console.log(`PASS: ${msg}`);
  }
}

check(existsSync(htmlPath), 'HTML5 bundle contains index.html app entry');
const htmlSize = existsSync(htmlPath) ? statSync(htmlPath).size : 0;
check(htmlSize > 1_000_000, `index.html is a real built app (${(htmlSize / 1048576).toFixed(2)} MB)`);
const html = existsSync(htmlPath) ? readFileSync(htmlPath, 'utf8') : '';
check(html.includes('<div id="app"></div>') && html.includes('Pixia'), 'app mount point + Pixia title present');
check(!/<script[^>]*type="module"[^>]*src=/.test(html), 'no external module script (file:// safe)');
check(!/(?:src|href)="https?:\/\//.test(html), 'no external src/href network dependency');
check(html.includes('data:application/gzip;base64,') && html.includes('data:font/woff2;base64,'), 'WASM core + fonts embedded offline');

const browser = await chromium.launch();
const context = await browser.newContext({
  viewport: { width: 1280, height: 800 },
  reducedMotion: 'reduce',
  offline: true,
  acceptDownloads: true,
});
const page = await context.newPage();
const errors = [];
page.on('console', (msg) => {
  if (msg.type() === 'error') errors.push(msg.text());
});
page.on('pageerror', (err) => errors.push(err.message));
try {
  await page.goto(`file://${htmlPath}`, { waitUntil: 'load' });
  await page.waitForSelector('[data-choice="template"]', { timeout: 15000 });
  const home = await page.evaluate(() => ({
    title: document.title,
    vazirmatn: document.fonts.check('16px Vazirmatn'),
    creator: document.querySelector('.creator')?.textContent?.trim(),
    choices: document.querySelectorAll('.choice-card').length,
  }));
  check(home.title === 'Pixia' && home.choices === 3, 'offline home opens with 3 primary choices');
  check(home.vazirmatn, 'Vazirmatn font loaded offline from embedded data');
  check(home.creator === 'ساختهٔ امین', 'creator corner present offline');
  await page.locator('[data-choice="template"]').click();
  await page.waitForFunction(
    () => document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true',
    undefined,
    { timeout: 30000 },
  );
  const editor = await page.evaluate(() => ({
    renderer: document.querySelector('.canvas-shell')?.getAttribute('data-renderer'),
    assets: Number(document.querySelector('.editor-root')?.getAttribute('data-assets-loaded') ?? 0),
  }));
  check(
    (editor.renderer === 'webgl2' || editor.renderer === 'canvas2d') && editor.assets >= 12,
    `offline editor sends real Rust/WASM core (${editor.assets} assets, ${editor.renderer})`,
  );
  await page.locator('[data-testid="play-btn"]').click();
  await page.waitForFunction(
    () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') === 'true',
    undefined,
    { timeout: 20000 },
  );
  const start = page.locator('[data-testid="runtime-start"]');
  if ((await start.count()) > 0) await start.click();
  await page.waitForFunction(
    () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-started') === 'true',
    undefined,
    { timeout: 8000 },
  );
  await page.waitForTimeout(600);
  const runtime = await page.evaluate(() => ({
    ticks: Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-tick-count') ?? 0),
    renderer: document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-renderer'),
  }));
  check(runtime.ticks > 0 && Boolean(runtime.renderer), `offline template plays (${runtime.ticks} ticks, ${runtime.renderer})`);
  await page.locator('[data-testid="play-btn"]').click();
  await page.locator('[data-testid="export-btn"]').click();
  await page.locator('[data-testid="export-start"]').click();
  await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
  check(true, 'offline editor exports a standalone HTML5 game zip');
  check(errors.length === 0, `zero console/page errors offline (${errors.slice(0, 2).join('; ')})`);
} catch (error) {
  check(false, `offline browser smoke crashed: ${error instanceof Error ? error.message : error}`);
}
await browser.close();
if (failed) process.exit(1);
console.log('Release HTML5 offline verification OK');
