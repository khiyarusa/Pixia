#!/usr/bin/env node
// Stage 55: CPU-throttled profile probe for editor start + template play.
import { createRequire } from 'node:module';
import { preview } from 'vite';
const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { chromium } = require('@playwright/test');
const server = await preview({ root: process.cwd(), preview: { port: 4174, host: '127.0.0.1', strictPort: true } });
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
const page = await context.newPage();
const cdp = await context.newCDPSession(page);
await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 });
const t0 = Date.now();
await page.goto('http://127.0.0.1:4174/?template=platformer', { waitUntil: 'networkidle' });
await page.locator('[data-choice="template"]').click();
await page.locator('.editor-root').waitFor();
const openMs = Date.now() - t0;
await page.locator('[data-testid="play-btn"]').click();
await page.waitForSelector('[data-testid="runtime-shell"]');
await page.waitForFunction(() => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') === 'true');
await page.waitForTimeout(800);
const stats = await page.evaluate(() => {
  const shell = document.querySelector('[data-testid="runtime-shell"]');
  return { frameMs: Number(shell?.getAttribute('data-frame-ms') ?? 0), drawCalls: Number(shell?.getAttribute('data-draw-calls') ?? 0), renderer: shell?.getAttribute('data-runtime-renderer') };
});
console.log(JSON.stringify({ cpuThrottle: 4, openMs, ...stats }));
await browser.close();
await new Promise((r) => server.httpServer.close(r));
