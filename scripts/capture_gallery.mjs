#!/usr/bin/env node
// Stage 29 preview capture pipeline: opens each real template in the built
// preview, plays it for a short beat and records a poster PNG + short webm
// (real captures, no mockups). Run after `npm run build`.
import { createRequire } from 'node:module';
import { mkdirSync, readFileSync, writeFileSync, unlinkSync } from 'node:fs';
import { join } from 'node:path';
import { preview } from 'vite';

const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { chromium } = require('@playwright/test');
const sharpModule = require('sharp');
const sharp = sharpModule.default ?? sharpModule;

const root = process.cwd();
const manifest = JSON.parse(readFileSync(join(root, 'templates/manifest.json'), 'utf8'));
const outDir = join(root, 'src/assets/gallery');
const tmpDir = '/tmp/opencode/pixia-gallery-video';
mkdirSync(outDir, { recursive: true });
mkdirSync(tmpDir, { recursive: true });

const server = await preview({
  root,
  preview: { port: 4175, host: '127.0.0.1', strictPort: true },
});
const browser = await chromium.launch();
const errors = [];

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
    await page.waitForTimeout(320);
    await key('keydown', 'Space');
    await page.waitForTimeout(120);
    await key('keyup', 'Space');
    await key('keydown', 'ArrowUp');
  } else if (id === 'puzzle') {
    await key('keydown', 'ArrowRight');
    await page.waitForTimeout(160);
    await key('keyup', 'ArrowRight');
    await key('keydown', 'ArrowDown');
  } else if (id === 'shooter') {
    await key('keydown', 'KeyD');
    await page.mouse.move(880, 380);
    await page.waitForTimeout(250);
    await page.mouse.down();
  }
  await page.waitForTimeout(1250);
  if (id === 'platformer' || id === 'topdown') {
    await key('keyup', 'ArrowRight');
    await key('keyup', 'Space');
    await key('keyup', 'ArrowDown');
  } else if (id === 'runner') {
    await key('keyup', 'ArrowUp');
  } else if (id === 'puzzle') {
    await key('keyup', 'ArrowDown');
  } else if (id === 'shooter') {
    await key('keyup', 'KeyD');
    await page.mouse.up();
  }
}

for (const template of manifest.templates) {
  const context = await browser.newContext({
    viewport: { width: 1280, height: 800 },
    reducedMotion: 'reduce',
    deviceScaleFactor: 1,
    recordVideo: { dir: tmpDir, size: { width: 320, height: 200 } },
  });
  const page = await context.newPage();
  page.on('console', (msg) => {
    if (msg.type() === 'error') errors.push(`${template.id}: ${msg.text()}`);
  });
  page.on('pageerror', (err) => errors.push(`${template.id}: ${err.message}`));
  await page.goto(`http://127.0.0.1:4175/?template=${template.id}`, { waitUntil: 'networkidle' });
  await page.waitForTimeout(300);
  await page.locator('[data-choice="template"]').click();
  await page.waitForFunction(
    () => document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true',
    undefined,
    { timeout: 30000 },
  );
  await page.waitForTimeout(350);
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
  await page.waitForTimeout(150);
  await playInput(page, template.id);
  const shot = await page.screenshot();
  const resized = await sharp(shot).resize(480, 300, { fit: 'cover' }).png({ compressionLevel: 9 }).toBuffer();
  writeFileSync(join(outDir, template.poster), resized);
  const video = page.video();
  await context.close();
  const videoPath = await video.path();
  const raw = readFileSync(videoPath);
  const targetVideo = join(outDir, template.video);
  writeFileSync(targetVideo, raw);
  try {
    unlinkSync(videoPath);
  } catch {
    // temp cleanup is best-effort
  }
  console.log(`${template.id}: poster ${(resized.length / 1024).toFixed(1)} KB, video ${(raw.length / 1024).toFixed(1)} KB`);
}
await browser.close();
await new Promise((resolve) => server.httpServer.close(resolve));
if (errors.length > 0) {
  console.error('capture errors:', errors);
  process.exit(1);
}
console.log('Gallery captures written to src/assets/gallery');
