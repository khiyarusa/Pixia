#!/usr/bin/env node
// Real Chromium screenshots + smoke assertions for the Pixia home screen.
// Uses the pinned dev tools in tools/devtools (Playwright 1.66.1).
import { createRequire } from 'node:module';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { preview } from 'vite';

const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { chromium } = require('@playwright/test');

const root = process.cwd();
const shotsDir = join(root, 'screenshots');
mkdirSync(shotsDir, { recursive: true });

const server = await preview({
  root,
  preview: { port: 4173, host: '127.0.0.1', strictPort: true },
});

const browser = await chromium.launch();
const errors = [];
let failed = false;

function check(condition, message) {
  if (!condition) {
    console.error(`FAIL: ${message}`);
    failed = true;
  } else {
    console.log(`PASS: ${message}`);
  }
}

try {
  for (const viewport of [
    { width: 1280, height: 800, tag: '1280x800' },
    { width: 1920, height: 1080, tag: '1920x1080' },
  ]) {
    const context = await browser.newContext({
      viewport: { width: viewport.width, height: viewport.height },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`${viewport.tag}: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`${viewport.tag}: ${err.message}`));

    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await page.evaluate(() => document.fonts.ready);

    // fa (default) — RTL
    const faInfo = await page.evaluate(() => ({
      lang: document.documentElement.lang,
      dir: document.documentElement.dir,
      cards: document.querySelectorAll('.choice-card').length,
      creator: document.querySelector('.creator')?.textContent?.trim(),
      overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      vazirmatn: document.fonts.check('16px Vazirmatn'),
      h1: document.querySelector('h1')?.textContent?.trim(),
      h1Box: document.querySelector('h1')?.getBoundingClientRect().toJSON(),
    }));
    check(faInfo.lang === 'fa' && faInfo.dir === 'rtl', `${viewport.tag} fa is RTL`);
    check(faInfo.cards === 3, `${viewport.tag} fa has exactly 3 primary choices`);
    check(faInfo.creator === 'ساختهٔ امین', `${viewport.tag} creator corner present`);
    check(faInfo.overflow <= 1, `${viewport.tag} fa no horizontal overflow (${faInfo.overflow})`);
    check(faInfo.vazirmatn, `${viewport.tag} Vazirmatn font loaded`);
    check(faInfo.h1 === 'بازی‌تو بساز', `${viewport.tag} fa hero copy`);
    check(
      faInfo.h1Box && faInfo.h1Box.height < faInfo.h1Box.width,
      `${viewport.tag} fa hero is horizontal (not vertical letter-under-letter)`,
    );
    await page.screenshot({ path: join(shotsDir, `home-fa-${viewport.tag}.png`) });

    // toggle to English — LTR
    await page.getByRole('button', { name: 'تغییر زبان' }).click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    const enInfo = await page.evaluate(() => ({
      lang: document.documentElement.lang,
      dir: document.documentElement.dir,
      cards: document.querySelectorAll('.choice-card').length,
      overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      h1: document.querySelector('h1')?.textContent?.trim(),
      inter: document.fonts.check('16px Inter'),
    }));
    check(enInfo.lang === 'en' && enInfo.dir === 'ltr', `${viewport.tag} en is LTR`);
    check(enInfo.cards === 3, `${viewport.tag} en has exactly 3 primary choices`);
    check(enInfo.overflow <= 1, `${viewport.tag} en no horizontal overflow (${enInfo.overflow})`);
    check(enInfo.h1 === 'Build your game', `${viewport.tag} en hero copy`);
    check(enInfo.inter, `${viewport.tag} Inter font loaded`);
    await page.screenshot({ path: join(shotsDir, `home-en-${viewport.tag}.png`) });

    await context.close();
  }

  // Interaction smoke: choosing a card shows a friendly toast.
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
  const page = await context.newPage();
  await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
  await page.locator('[data-choice="template"]').click();
  const toast = await page.locator('.toast.show').textContent();
  check((toast ?? '').includes('مرحلهٔ بعد'), 'template choice shows a friendly status toast');
  await context.close();
} finally {
  await browser.close();
  await new Promise((resolve) => server.httpServer.close(resolve));
}

check(errors.length === 0, `zero console/page errors (${errors.join('; ')})`);
if (failed) process.exit(1);
console.log('Screenshots + home smoke checks OK');
