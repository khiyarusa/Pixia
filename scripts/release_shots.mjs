#!/usr/bin/env node
// Captures real fa/en screenshots for stage 50 (?tutorial=1), stage 52
// (?help=1) and stage 56 (?theme=light) from the running app. Use --update to
// write goldens; otherwise compares against committed files with pixelmatch.
import { createRequire } from 'node:module';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { preview } from 'vite';

const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { chromium } = require('@playwright/test');
const pixelmatchModule = require('pixelmatch');
const pixelmatch = pixelmatchModule.default ?? pixelmatchModule;
const { PNG } = require('pngjs');

const UPDATE = process.argv.includes('--update');
const MAX_DIFF_RATIO = 0.001;
const root = process.cwd();
const shotsDir = join(root, 'screenshots');
const diffsDir = join(shotsDir, 'diffs');
mkdirSync(shotsDir, { recursive: true });

const server = await preview({ root, preview: { port: 4174, host: '127.0.0.1', strictPort: true } });
const browser = await chromium.launch();
let failed = false;
function check(ok, msg) {
  if (!ok) {
    console.error(`FAIL: ${msg}`);
    failed = true;
  } else {
    console.log(`PASS: ${msg}`);
  }
}
function captureAndCompare(name, buffer) {
  const target = join(shotsDir, name);
  if (UPDATE) {
    writeFileSync(target, buffer);
    console.log(`UPDATED: ${name}`);
    return;
  }
  if (!existsSync(target)) {
    console.error(`FAIL: missing golden ${name}`);
    failed = true;
    return;
  }
  const golden = PNG.sync.read(readFileSync(target));
  const current = PNG.sync.read(buffer);
  if (golden.width !== current.width || golden.height !== current.height) {
    console.error(`FAIL: ${name} size mismatch`);
    failed = true;
    return;
  }
  const diff = new PNG({ width: golden.width, height: golden.height });
  const diffPixels = pixelmatch(golden.data, current.data, diff.data, golden.width, golden.height, {
    threshold: 0.1,
    includeAA: true,
  });
  const ratio = diffPixels / (golden.width * golden.height);
  if (ratio > MAX_DIFF_RATIO) {
    mkdirSync(diffsDir, { recursive: true });
    writeFileSync(join(diffsDir, name), PNG.sync.write(diff));
    console.error(`FAIL: golden ${name} differs by ${(ratio * 100).toFixed(3)}%`);
    failed = true;
  } else {
    console.log(`PASS: golden ${name} clean (${diffPixels} px differ)`);
  }
}
async function waitForPaint(page) {
  await page.evaluate(() => document.fonts.ready);
  await page.evaluate(
    () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true)))),
  );
}

async function captureFeature(feature) {
  for (const lang of ['fa', 'en']) {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    const errors = [];
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(msg.text());
    });
    page.on('pageerror', (err) => errors.push(err.message));
    try {
      await page.goto(`http://127.0.0.1:4174/${feature.query}`, { waitUntil: 'networkidle' });
      await waitForPaint(page);
      if (lang === 'en') {
        await page.locator('.lang-toggle').click();
        await page.waitForFunction(() => document.documentElement.lang === 'en');
      }
      check(
        (await page.evaluate(() => document.documentElement.dir)) === (lang === 'fa' ? 'rtl' : 'ltr'),
        `${feature.id} ${lang} direction is correct`,
      );
      await page.locator('[data-choice="template"]').click();
      await page.waitForFunction(
        () => document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true',
        undefined,
        { timeout: 30000 },
      );
      await page.waitForSelector(feature.selector, { timeout: 15000 });
      await waitForPaint(page);
      if (feature.id === 'light-theme') {
        const theme = await page.evaluate(() => ({
          attr: document.documentElement.dataset.theme,
          bg: getComputedStyle(document.body).backgroundColor,
        }));
        check(theme.attr === 'light' && theme.bg !== 'rgb(20, 22, 29)', `light theme applied in ${lang} (${theme.bg})`);
      }
      captureAndCompare(`${feature.id}-${lang}-1280x800.png`, await page.screenshot());
      check(errors.length === 0, `${feature.id} ${lang} zero console errors`);
    } catch (error) {
      check(false, `${feature.id} ${lang} crashed: ${error instanceof Error ? error.message : error}`);
    }
    await context.close();
  }
}

try {
  await captureFeature({ id: 'tutorial', query: '?template=platformer&tutorial=1', selector: '[data-testid="tutorial-overlay"]' });
  await captureFeature({ id: 'help', query: '?template=platformer&help=1', selector: '[data-testid="help-panel"]' });
  await captureFeature({ id: 'light-theme', query: '?template=platformer&theme=light', selector: '.editor-root' });
} finally {
  await browser.close();
  await new Promise((resolve) => server.httpServer.close(resolve));
}
if (failed) process.exit(1);
console.log(UPDATE ? 'Release screenshots updated OK' : 'Release screenshots + goldens OK');
