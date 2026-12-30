#!/usr/bin/env node
// Stage 29 CI playtest matrix: every template from templates/manifest.json is
// opened in the real editor preview, played, exported to standalone HTML5 and
// played again from file://. Red on any console error or no tick progress.
import { createRequire } from 'node:module';
import { existsSync, mkdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { preview } from 'vite';

const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { chromium } = require('@playwright/test');

const root = process.cwd();
const manifest = JSON.parse(readFileSync(join(root, 'templates/manifest.json'), 'utf8'));
const required = [
  'id', 'folder', 'nameFa', 'nameEn', 'taglineFa', 'taglineEn', 'genreFa', 'genreEn',
  'difficultyFa', 'difficultyEn', 'minutes', 'accent', 'poster', 'video', 'tutorialFa',
  'tutorialEn', 'creditsFa', 'creditsEn', 'licence', 'feel', 'sound', 'juice',
];
let failed = false;
function check(condition, message) {
  if (!condition) {
    console.error(`FAIL: ${message}`);
    failed = true;
  } else {
    console.log(`PASS: ${message}`);
  }
}

check(manifest.schemaVersion === 1, 'template manifest schemaVersion is 1');
check(manifest.templates.length === 5, `manifest lists five templates (${manifest.templates.length})`);
for (const tpl of manifest.templates) {
  for (const key of required) {
    if (tpl[key] === undefined || tpl[key] === null || tpl[key] === '') {
      check(false, `${tpl.id} manifest missing ${key}`);
    }
  }
  check(tpl.licence === 'CC0-1.0', `${tpl.id} licence is CC0-1.0`);
  check(
    existsSync(join(root, 'templates', tpl.folder, 'project.json')),
    `${tpl.id} project exists`,
  );
  for (const media of [tpl.poster, tpl.video]) {
    check(
      existsSync(join(root, 'src/assets/gallery', media)) &&
        statSync(join(root, 'src/assets/gallery', media)).size > 1000,
      `${tpl.id} real preview ${media} exists`,
    );
  }
  check(
    tpl.tutorialFa.length >= 2 && tpl.tutorialEn.length >= 2,
    `${tpl.id} has fa/en tutorial hints`,
  );
}

async function playInput(page, id) {
  const key = (type, code) =>
    page.evaluate(
      ([type, code]) =>
        window.dispatchEvent(
          new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }),
        ),
      [type, code],
    );
  if (id === 'platformer') {
    await key('keydown', 'ArrowRight');
    await key('keydown', 'Space');
  } else if (id === 'topdown') {
    await key('keydown', 'ArrowRight');
    await key('keydown', 'ArrowDown');
  } else if (id === 'runner') {
    await page.waitForTimeout(250);
    await key('keydown', 'Space');
    await page.waitForTimeout(100);
    await key('keyup', 'Space');
    await key('keydown', 'ArrowUp');
  } else if (id === 'puzzle') {
    await key('keydown', 'ArrowRight');
    await page.waitForTimeout(160);
    await key('keyup', 'ArrowRight');
  } else if (id === 'shooter') {
    await key('keydown', 'KeyD');
    await page.mouse.move(860, 380);
    await page.waitForTimeout(180);
    await page.mouse.down();
  }
  await page.waitForTimeout(850);
  if (id === 'platformer' || id === 'topdown') {
    await key('keyup', 'ArrowRight');
    await key('keyup', 'Space');
    await key('keyup', 'ArrowDown');
  } else if (id === 'runner') {
    await key('keyup', 'ArrowUp');
  } else if (id === 'shooter') {
    await key('keyup', 'KeyD');
    await page.mouse.up();
  }
}

const server = await preview({
  root,
  preview: { port: 4176, host: '127.0.0.1', strictPort: true },
});
const browser = await chromium.launch();
const workDir = '/tmp/opencode/pixia-template-matrix';
rmSync(workDir, { recursive: true, force: true });
mkdirSync(workDir, { recursive: true });

for (const tpl of manifest.templates) {
  const context = await browser.newContext({
    viewport: { width: 1280, height: 800 },
    reducedMotion: 'reduce',
    deviceScaleFactor: 1,
    acceptDownloads: true,
  });
  const page = await context.newPage();
  const errors = [];
  page.on('console', (msg) => {
    if (msg.type() === 'error') errors.push(msg.text());
  });
  page.on('pageerror', (err) => errors.push(err.message));
  try {
    await page.goto(`http://127.0.0.1:4176/?template=${tpl.id}`, { waitUntil: 'networkidle' });
    await page.locator('[data-choice="template"]').click();
    await page.waitForFunction(
      () => document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true',
      undefined,
      { timeout: 30000 },
    );
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
      undefined,
      { timeout: 20000 },
    );
    const start = page.locator('[data-testid="runtime-start"]');
    if ((await start.count()) > 0) await start.click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-started') === 'true',
      undefined,
      { timeout: 8000 },
    );
    await playInput(page, tpl.id);
    const previewTick = Number(
      await page
        .locator('[data-testid="runtime-shell"]')
        .getAttribute('data-tick-count'),
    );
    check(previewTick > 0, `${tpl.id} preview play advances ticks (${previewTick})`);
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]') === null ||
        document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
      undefined,
      { timeout: 8000 },
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const zipPath = join(workDir, `${tpl.id}.zip`);
    const dir = join(workDir, tpl.id);
    const download = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    await (await download).saveAs(zipPath);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    rmSync(dir, { recursive: true, force: true });
    mkdirSync(dir, { recursive: true });
    execFileSync('unzip', ['-q', zipPath, '-d', dir]);
    const exported = await context.newPage();
    exported.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`export: ${msg.text()}`);
    });
    exported.on('pageerror', (err) => errors.push(`export: ${err.message}`));
    await exported.goto(`file://${join(dir, 'index.html')}?lang=fa`);
    await exported.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    const expStart = exported.locator('[data-testid="runtime-start"]');
    if ((await expStart.count()) > 0) await expStart.click();
    await exported.waitForFunction(
      () =>
        document.getElementById('game-root')?.getAttribute('data-started') === 'true',
      undefined,
      { timeout: 8000 },
    );
    await playInput(exported, tpl.id);
    const exportTick = Number(
      await exported.evaluate(() => document.getElementById('game-root')?.getAttribute('data-tick') ?? '-1'),
    );
    const renderer = await exported.evaluate(
      () => document.getElementById('game-root')?.getAttribute('data-renderer') ?? '',
    );
    check(
      exportTick > 0 && Boolean(renderer) && errors.length === 0,
      `${tpl.id} exported HTML5 playtest green (tick ${exportTick}, ${renderer}, ${errors.length} errors)`,
    );
    await exported.close();
    if (errors.length > 0) console.error(`  ${tpl.id} errors:`, errors.slice(0, 3));
  } catch (error) {
    check(false, `${tpl.id} matrix run crashed: ${error instanceof Error ? error.message : error}`);
  }
  await context.close();
}
await browser.close();
await new Promise((resolve) => server.httpServer.close(resolve));
if (failed) {
  console.error('Template matrix FAILED');
  process.exit(1);
}
console.log('Template matrix OK: 5 templates preview + exported HTML5');
