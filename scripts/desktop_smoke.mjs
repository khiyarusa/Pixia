#!/usr/bin/env node
// Headless smoke boot of the desktop wrapper's byte-identical HTML5 core (file://).
import { createRequire } from 'node:module';
import { join } from 'node:path';
const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { chromium } = require('@playwright/test');
const dir = process.argv[2] ?? '/tmp/opencode/pixia-desktop-sample';
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
await page.goto('file://' + join(dir, 'desktop-bundle/game/index.html'), { waitUntil: 'load' });
await page.waitForFunction(
  () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
  undefined,
  { timeout: 20000 },
);
const boot = await page.evaluate(() => ({
  ready: document.getElementById('game-root')?.getAttribute('data-export-ready'),
  hasMenu: !!document.querySelector('[data-testid="export-start"], [data-testid="runtime-start"], .screen'),
  desktopSaves: typeof window.__PIXIA_DESKTOP_SAVES__,
}));
console.log('desktop smoke boot:', JSON.stringify(boot), 'errors:', errors.length);
if (errors.length) {
  console.error(errors.join('\n'));
  process.exit(1);
}
if (boot.ready !== 'true' || !boot.hasMenu) process.exit(1);
await browser.close();
console.log('desktop smoke OK');
