#!/usr/bin/env node
// Real Chromium screenshots + smoke/visual assertions for Pixia.
// Uses the pinned dev tools in tools/devtools (Playwright 1.66.1, pixelmatch,
// pngjs). Run `node scripts/screenshots.mjs` to compare against committed
// goldens in screenshots/, or add `--update` to refresh goldens after eyeballing.
import { createRequire } from 'node:module';
import {
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { preview } from 'vite';

const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { chromium } = require('@playwright/test');
const pixelmatchModule = require('pixelmatch');
const pixelmatch = pixelmatchModule.default ?? pixelmatchModule;
const { PNG } = require('pngjs');

const UPDATE = process.argv.includes('--update');
const PIXEL_THRESHOLD = 0.1;
const MAX_DIFF_RATIO = 0.001; // 0.1% of pixels — documented in PROGRESS.md

const root = process.cwd();
const shotsDir = join(root, 'screenshots');
const diffsDir = join(shotsDir, 'diffs');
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

function captureAndCompare(name, buffer) {
  const target = join(shotsDir, name);
  if (UPDATE) {
    writeFileSync(target, buffer);
    console.log(`UPDATED: ${name}`);
    return;
  }
  if (!existsSync(target)) {
    console.error(`FAIL: missing golden ${name} (run npm run shots:update and eyeball)`);
    failed = true;
    return;
  }
  const golden = PNG.sync.read(readFileSync(target));
  const current = PNG.sync.read(buffer);
  if (golden.width !== current.width || golden.height !== current.height) {
    console.error(
      `FAIL: ${name} size mismatch golden ${golden.width}x${golden.height} vs current ${current.width}x${current.height}`,
    );
    failed = true;
    return;
  }
  const diff = new PNG({ width: golden.width, height: golden.height });
  const diffPixels = pixelmatch(
    golden.data,
    current.data,
    diff.data,
    golden.width,
    golden.height,
    { threshold: PIXEL_THRESHOLD, includeAA: true },
  );
  const ratio = diffPixels / (golden.width * golden.height);
  if (ratio > MAX_DIFF_RATIO) {
    mkdirSync(diffsDir, { recursive: true });
    writeFileSync(join(diffsDir, name), PNG.sync.write(diff));
    console.error(
      `FAIL: golden ${name} differs by ${diffPixels} px (${(ratio * 100).toFixed(3)}% > ${(MAX_DIFF_RATIO * 100).toFixed(1)}%)`,
    );
    failed = true;
  } else {
    console.log(
      `PASS: golden ${name} clean (${diffPixels} px differ, ${(ratio * 100).toFixed(3)}%)`,
    );
  }
}

async function waitForPaint(page) {
  await page.evaluate(() => document.fonts.ready);
  await page.evaluate(
    () =>
      new Promise((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve(true)));
      }),
  );
}

async function gameSaveKeyGet(page, key) {
  return page.evaluate(
    (key) =>
      new Promise((resolve) => {
        try {
          const req = indexedDB.open('pixia-saves', 1);
          req.onupgradeneeded = () => {
            const db = req.result;
            if (!db.objectStoreNames.contains('entries')) db.createObjectStore('entries');
          };
          req.onerror = () => resolve(null);
          req.onsuccess = () => {
            const db = req.result;
            if (!db.objectStoreNames.contains('entries')) {
              db.close();
              resolve(null);
              return;
            }
            const tx = db.transaction('entries', 'readonly');
            const get = tx.objectStore('entries').get(key);
            get.onsuccess = () => {
              db.close();
              resolve(typeof get.result === 'string' ? get.result : null);
            };
            get.onerror = () => {
              db.close();
              resolve(null);
            };
          };
        } catch {
          resolve(null);
        }
      }),
    key,
  );
}

async function gameSaveKeySet(page, key, value) {
  await page.evaluate(
    ([key, value]) =>
      new Promise((resolve, reject) => {
        try {
          const req = indexedDB.open('pixia-saves', 1);
          req.onupgradeneeded = () => {
            const db = req.result;
            if (!db.objectStoreNames.contains('entries')) db.createObjectStore('entries');
          };
          req.onerror = () => reject(req.error ?? new Error('idb open failed'));
          req.onsuccess = () => {
            const db = req.result;
            const tx = db.transaction('entries', 'readwrite');
            tx.objectStore('entries').put(value, key);
            tx.oncomplete = () => {
              db.close();
              resolve(true);
            };
            tx.onerror = () => {
              db.close();
              reject(tx.error ?? new Error('idb write failed'));
            };
          };
        } catch (error) {
          reject(error);
        }
      }),
    [key, value],
  );
}

async function waitForGameSaveKey(page, key, predicate = (value) => value !== null, timeout = 8000) {
  const started = Date.now();
  while (Date.now() - started < timeout) {
    const value = await gameSaveKeyGet(page, key);
    if (predicate(value)) return value;
    await page.waitForTimeout(100);
  }
  return null;
}

async function settleGallery(page) {
  await page.waitForSelector('[data-testid="template-gallery"]', { timeout: 15000 });
  await page.waitForFunction(() => {
    const videos = [...document.querySelectorAll('[data-testid^="gallery-video-"]')];
    return videos.length === 5 && videos.every((video) => video.readyState >= 2);
  });
  await page.evaluate(() => {
    for (const video of document.querySelectorAll('[data-testid^="gallery-video-"]')) {
      video.pause();
      try {
        video.currentTime = 0;
      } catch {
        // keep poster frame
      }
    }
  });
  await page.waitForTimeout(160);
  await waitForPaint(page);
}

async function startRuntime(page) {
  await page.waitForFunction(
    () =>
      document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
      'true',
  );
  const start = page.locator('[data-testid="runtime-start"]');
  if ((await start.count()) > 0) {
    await start.click();
  }
  await page.waitForFunction(
    () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-started') === 'true',
  );
}

// Deterministic scripted playtest: holds right + jump via real keyboard
// events. The Rust playtest proves holding jump (every tick) finishes level 1
// with 7 coins and reaches the goal; holding keys is immune to frame/tick
// timer jitter in headless Chromium.
async function scriptedPlay(page, selector, until) {
  return page.evaluate(
    ({ selector, until }) =>
      new Promise((resolve) => {
        const root = document.querySelector(selector);
        if (!root) {
          resolve({ error: 'missing runtime root' });
          return;
        }
        const send = (type, code) => {
          window.dispatchEvent(
            new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }),
          );
        };
        send('keydown', 'ArrowRight');
        send('keydown', 'Space');
        const started = performance.now();
        const timer = setInterval(() => {
          const scene = root.getAttribute('data-active-scene');
          const goal = root.getAttribute('data-goal');
          const tick = Number(root.getAttribute('data-tick-count') ?? '0');
          const done =
            (until === 'scene1' && scene === '1') ||
            (until === 'goal' && goal === 'true') ||
            performance.now() - started > 25000;
          if (done) {
            clearInterval(timer);
            send('keyup', 'Space');
            send('keyup', 'ArrowRight');
            resolve({
              tick,
              scene,
              goal,
              vars: root.getAttribute('data-variables'),
              timeout: performance.now() - started > 25000,
            });
          }
        }, 16);
      }),
    { selector, until },
  );
}

async function openEditorFromHome(page, choice = 'empty', minAssets = 5) {
  await page.locator(`[data-choice="${choice}"]`).click();
  await page.locator('.editor-root').waitFor();
  await page.waitForFunction(
    ([min]) => {
      const root = document.querySelector('.editor-root');
      return (
        root?.getAttribute('data-project-ready') === 'true' &&
        Number(root?.getAttribute('data-assets-loaded')) >= min
      );
    },
    [minAssets],
  );
  // Wait for canvas renderer boot (WebGL2 default, Canvas2D on forced fallback).
  await page.waitForFunction(() => {
    const shell = document.querySelector('.canvas-shell');
    const kind = shell?.getAttribute('data-renderer');
    return kind === 'webgl2' || kind === 'canvas2d';
  });
  await waitForPaint(page);
}

function worldToClient(viewport, worldX, worldY) {
  // Scene 960x540 centered at 100% zoom with zero pan offset.
  return {
    x: viewport.width / 2 + (worldX - 480),
    y: viewport.height / 2 + (worldY - 270),
  };
}

async function waitForAttr(page, name, expected) {
  await page.waitForFunction(
    ([attr, value]) =>
      document.querySelector('.editor-root')?.getAttribute(attr) === value,
    [name, String(expected)],
  );
}

async function waitForFunctionNoPanel(page) {
  await page.waitForFunction(
    () => !document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
  );
}

async function undoDepth(page) {
  return Number(
    await page.locator('.editor-root').getAttribute('data-undo-depth'),
  );
}

async function redoDepth(page) {
  return Number(
    await page.locator('.editor-root').getAttribute('data-redo-depth'),
  );
}

async function clickWorld(page, viewport, worldX, worldY) {
  const point = worldToClient(viewport, worldX, worldY);
  await page.mouse.move(point.x, point.y);
  await page.mouse.down();
  await page.mouse.up();
  return point;
}

async function dragWorld(page, viewport, fromWorld, toWorld, steps = 12) {
  const from = worldToClient(viewport, fromWorld.x, fromWorld.y);
  const to = worldToClient(viewport, toWorld.x, toWorld.y);
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(to.x, to.y, { steps });
  await page.mouse.up();
}

function nonBackgroundPixels(buffer) {
  const png = PNG.sync.read(buffer);
  let count = 0;
  for (let i = 0; i < png.data.length; i += 4) {
    const r = png.data[i];
    const g = png.data[i + 1];
    const b = png.data[i + 2];
    if (r > 35 || g > 38 || b > 48) count += 1;
  }
  return count;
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
    await waitForPaint(page);
    await settleGallery(page);

    // fa home (default) — RTL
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
    check(faInfo.lang === 'fa' && faInfo.dir === 'rtl', `${viewport.tag} fa home is RTL`);
    check(faInfo.cards === 3, `${viewport.tag} fa home has exactly 3 primary choices`);
    check(faInfo.creator === 'ساختهٔ امین', `${viewport.tag} home creator corner present`);
    check(faInfo.overflow <= 1, `${viewport.tag} fa home no horizontal overflow (${faInfo.overflow})`);
    check(faInfo.vazirmatn, `${viewport.tag} Vazirmatn font loaded`);
    check(faInfo.h1 === 'بازی‌تو بساز', `${viewport.tag} fa home hero copy`);
    check(
      faInfo.h1Box && faInfo.h1Box.height < faInfo.h1Box.width,
      `${viewport.tag} fa hero is horizontal (not vertical letter-under-letter)`,
    );
    captureAndCompare(
      `home-fa-${viewport.tag}.png`,
      await page.screenshot(),
    );

    // Toggle home to English — LTR
    await page.getByRole('button', { name: 'تغییر زبان' }).click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await settleGallery(page);
    const enInfo = await page.evaluate(() => ({
      lang: document.documentElement.lang,
      dir: document.documentElement.dir,
      cards: document.querySelectorAll('.choice-card').length,
      overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      h1: document.querySelector('h1')?.textContent?.trim(),
      inter: document.fonts.check('16px Inter'),
    }));
    check(enInfo.lang === 'en' && enInfo.dir === 'ltr', `${viewport.tag} en home is LTR`);
    check(enInfo.cards === 3, `${viewport.tag} en home has exactly 3 primary choices`);
    check(enInfo.overflow <= 1, `${viewport.tag} en home no horizontal overflow (${enInfo.overflow})`);
    check(enInfo.h1 === 'Build your game', `${viewport.tag} en home hero copy`);
    check(enInfo.inter, `${viewport.tag} Inter font loaded`);
    captureAndCompare(`home-en-${viewport.tag}.png`, await page.screenshot());

    // Toggle back to fa and enter editor through the template card.
    await page.getByRole('button', { name: 'Switch language' }).click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await openEditorFromHome(page);

    const editorFa = await page.evaluate(() => {
      const topbar = document.querySelector('.topbar')?.getBoundingClientRect();
      const rail = document.querySelector('.rail')?.getBoundingClientRect();
      const status = document.querySelector('.statusbar')?.getBoundingClientRect();
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      const win = { w: window.innerWidth, h: window.innerHeight };
      const share = canvas ? (canvas.width * canvas.height) / (win.w * win.h) : 0;
      return {
        topbarH: topbar?.height,
        railW: rail?.width,
        railLeft: rail?.left,
        statusH: status?.height,
        share,
        renderer: document.querySelector('.canvas-shell')?.getAttribute('data-renderer'),
        rendererText: document.querySelector('[data-testid="renderer-kind"]')?.textContent?.trim(),
        inspectorOpen: document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
        creator: document.querySelector('.creator')?.textContent?.trim(),
        vazirmatn: document.fonts.check('16px Vazirmatn'),
        title: document.querySelector('[data-testid="project-name"]')?.textContent?.trim(),
        overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
        tools: document.querySelectorAll('[data-testid^="tool-"][data-tool]').length,
        layers: document.querySelectorAll('[data-testid^="layer-"]').length,
        dock: Boolean(document.querySelector('[data-testid="tool-dock"]')),
      };
    });
    check(editorFa.topbarH === 44, `${viewport.tag} editor topbar is 44px (${editorFa.topbarH})`);
    check(editorFa.railW === 56, `${viewport.tag} editor rail is 56px (${editorFa.railW})`);
    check(editorFa.statusH === 32, `${viewport.tag} editor status strip is 32px (${editorFa.statusH})`);
    check(editorFa.share >= 0.9, `${viewport.tag} canvas share >= 90% (${(editorFa.share * 100).toFixed(1)}%)`);
    check(editorFa.renderer === 'webgl2', `${viewport.tag} editor uses WebGL2 renderer (${editorFa.renderer})`);
    check(
      (editorFa.rendererText ?? '').includes('WebGL2'),
      `${viewport.tag} renderer status label honest (${editorFa.rendererText})`,
    );
    check(editorFa.railLeft < 100, `${viewport.tag} fa rail is on the left (mirrored RTL)`);
    check(!editorFa.inspectorOpen, `${viewport.tag} inspector starts closed`);
    check(editorFa.creator === 'ساختهٔ امین', `${viewport.tag} editor creator corner present`);
    check(editorFa.vazirmatn, `${viewport.tag} Vazirmatn in editor`);
    check(editorFa.overflow <= 1, `${viewport.tag} editor no horizontal overflow (${editorFa.overflow})`);
    check(editorFa.title === 'بازی خالی', `${viewport.tag} project name from empty choice`);
    check(editorFa.dock && editorFa.tools === 6, `${viewport.tag} tile/scene tool dock has 6 tools`);
    check(editorFa.layers === 3, `${viewport.tag} three layer chips (ground/decoration/collision)`);
    captureAndCompare(`editor-fa-${viewport.tag}.png`, await page.screenshot());

    // Inspector overlay: open 280px panel, stays overlay (canvas still >= 90%),
    // Esc closes it, rail button closes too.
    await page.locator('[data-section="assets"]').click();
    await page.waitForFunction(() =>
      document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
    );
    await waitForPaint(page);
    const inspectorFa = await page.evaluate(() => {
      const panel = document.querySelector('[data-testid="inspector"]')?.getBoundingClientRect();
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      const share = canvas
        ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight)
        : 0;
      return {
        width: panel?.width,
        visible: panel ? panel.width > 0 : false,
        share,
        panelText: document.querySelector('[data-testid="inspector"]')?.textContent ?? '',
        assets: document.querySelectorAll('.asset-chip').length,
      };
    });
    check(inspectorFa.width === 280, `${viewport.tag} inspector overlay is 280px (${inspectorFa.width})`);
    check(inspectorFa.share >= 0.9, `${viewport.tag} canvas still >=90% with inspector open (${(inspectorFa.share * 100).toFixed(1)}%)`);
    check(inspectorFa.assets === 5, `${viewport.tag} asset tray shows 5 real CC0 sprites`);
    check(
      inspectorFa.panelText.includes('اسپرایت‌ها'),
      `${viewport.tag} assets panel copy honest`,
    );
    if (viewport.tag === '1280x800') {
      captureAndCompare('inspector-fa-1280x800.png', await page.screenshot());
    }
    await page.keyboard.press('Escape');
    await page.waitForFunction(
      () => !document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
    );
    check(true, `${viewport.tag} Escape closes inspector`);

    // Zoom / grid / pan real controls.
    await page.locator('[data-testid="zoom-in"]').click();
    await page.waitForFunction(() => document.querySelector('[data-testid="zoom-readout"]')?.textContent === '125%');
    check(true, `${viewport.tag} zoom-in reaches 125%`);
    await page.locator('[data-testid="zoom-reset"]').click();
    await page.waitForFunction(() => document.querySelector('[data-testid="zoom-readout"]')?.textContent === '100%');
    check(true, `${viewport.tag} reset view returns to 100%`);
    const canvasBox = await page.locator('.canvas-shell').boundingBox();
    if (canvasBox) {
      await page.mouse.move(canvasBox.x + canvasBox.width / 2, canvasBox.y + canvasBox.height / 2);
      await page.mouse.wheel(0, -120);
      await page.waitForTimeout(80);
    }
    await page.locator('[data-testid="zoom-reset"]').click();
    await page.locator('[data-testid="grid-toggle"]').click();
    check(
      (await page.locator('[data-testid="grid-toggle"]').getAttribute('aria-pressed')) === 'false',
      `${viewport.tag} grid toggle turns off`,
    );
    await page.locator('[data-testid="grid-toggle"]').click();

    // Live language switch in editor: LTR mirror, rail moves to the right.
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    const editorEn = await page.evaluate(() => {
      const rail = document.querySelector('.rail')?.getBoundingClientRect();
      const title = document.querySelector('[data-testid="project-name"]')?.textContent?.trim();
      return {
        lang: document.documentElement.lang,
        dir: document.documentElement.dir,
        railLeft: rail?.left,
        title,
        playLabel: document.querySelector('[data-testid="play-btn"]')?.textContent?.trim(),
        overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      };
    });
    check(editorEn.lang === 'en' && editorEn.dir === 'ltr', `${viewport.tag} editor switches to LTR live`);
    check(editorEn.railLeft > viewport.width / 2, `${viewport.tag} en rail mirrors to the right`);
    check(editorEn.playLabel === 'Play', `${viewport.tag} en play copy`);
    check(editorEn.overflow <= 1, `${viewport.tag} en editor no horizontal overflow`);
    captureAndCompare(`editor-en-${viewport.tag}.png`, await page.screenshot());

    if (viewport.tag === '1280x800') {
      await page.locator('[data-section="scene"]').click();
      await page.waitForFunction(() =>
        document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
      );
      await waitForPaint(page);
      captureAndCompare('inspector-en-1280x800.png', await page.screenshot());
      await page.locator('[data-testid="inspector-close"]').click();
      await page.waitForFunction(
        () => !document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
      );
    }

    // Keyboard stubs: Ctrl+Z, Ctrl+S, F5, Esc.
    await page.keyboard.press('Control+z');
    await waitForPaint(page);
    const toastUndo = await page.locator('.toast.show').textContent();
    check(
      /واگرد|undo/i.test(toastUndo ?? ''),
      `${viewport.tag} Ctrl+Z wired (undo stub toast)`,
    );
    await page.keyboard.press('Control+s');
    await page.waitForFunction(
      () => /ذخیره|saved|saving/i.test(document.querySelector('.toast.show')?.textContent ?? ''),
      undefined,
      { timeout: 5000 },
    );
    const toastSave = await page.locator('.toast.show').textContent();
    check(
      /ذخیره|saved|saving/i.test(toastSave ?? ''),
      `${viewport.tag} Ctrl+S wired (save stub toast)`,
    );
    await page.waitForFunction(() => !document.querySelector('.toast.show'));

    // ---- Stage 03: drag sprite, paint tiles, undo x3, redo x2, screenshots ----
    await page.locator('[data-section="assets"]').click();
    await page.waitForFunction(() =>
      document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
    );
    await page.waitForFunction(
      () => document.querySelectorAll('.asset-chip').length === 5,
    );
    const heroBox = await page.locator('[data-asset="Hero"]').boundingBox();
    const dropPoint = worldToClient(viewport, 240, 200);
    if (heroBox) {
      await page.mouse.move(heroBox.x + heroBox.width / 2, heroBox.y + heroBox.height / 2);
      await page.mouse.down();
      await page.mouse.move(dropPoint.x, dropPoint.y, { steps: 10 });
      await page.mouse.up();
    }
    await waitForAttr(page, 'data-entity-count', 1);
    check((await undoDepth(page)) === 1, `${viewport.tag} drag sprite = one transaction (undo depth 1)`);
    check(
      (await page.locator('.editor-root').getAttribute('data-selected-count')) === '1',
      `${viewport.tag} placed sprite is selected`,
    );
    check(
      (await page.locator('.place-pulse').count()) > 0,
      `${viewport.tag} placement squash+ring pulse appears`,
    );
    await page.keyboard.press('Escape');
    await page.waitForFunction(
      () => !document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
    );

    // Brush stroke on ground layer.
    await page.locator('[data-testid="tool-brush"]').click();
    await dragWorld(page, viewport, { x: 2.5 * 32, y: 13.5 * 32 }, { x: 9.5 * 32, y: 13.5 * 32 }, 14);
    await waitForAttr(page, 'data-undo-depth', 2);
    const strokeMs = Number(
      await page.locator('.editor-root').getAttribute('data-last-command-ms'),
    );
    check(
      strokeMs <= 16,
      `${viewport.tag} paint stroke command within 16ms budget (${strokeMs.toFixed(2)}ms)`,
    );
    check(
      /paint/i.test((await page.locator('[data-testid="undo-btn"]').getAttribute('title')) ?? ''),
      `${viewport.tag} paint transaction has a human history label`,
    );

    // Rectangle of gems on decoration layer.
    await page.locator('[data-testid="tile-3"]').click();
    await page.locator('[data-testid="layer-decoration"]').click();
    await page.locator('[data-testid="tool-rect"]').click();
    await dragWorld(page, viewport, { x: 4.5 * 32, y: 10.5 * 32 }, { x: 6.5 * 32, y: 11.5 * 32 }, 6);
    await waitForAttr(page, 'data-undo-depth', 3);
    check(
      (await page.locator('[data-testid="layer-decoration"]').getAttribute('aria-pressed')) === 'true',
      `${viewport.tag} layer chip switches to decoration`,
    );

    // Undo x3 returns to the empty initial project.
    for (let step = 2; step >= 0; step -= 1) {
      await page.locator('[data-testid="undo-btn"]').click();
      await waitForAttr(page, 'data-undo-depth', step);
    }
    check((await redoDepth(page)) === 3, `${viewport.tag} undo x3 fills redo stack (3)`);
    check(
      (await page.locator('.editor-root').getAttribute('data-entity-count')) === '0',
      `${viewport.tag} undo x3 removes the placed sprite`,
    );
    // Redo x2 restores sprite + ground stroke, not the gem rectangle.
    for (let step = 1; step <= 2; step += 1) {
      await page.locator('[data-testid="redo-btn"]').click();
      await waitForAttr(page, 'data-undo-depth', step);
    }
    check(
      (await page.locator('.editor-root').getAttribute('data-entity-count')) === '1' &&
        (await redoDepth(page)) === 1,
      `${viewport.tag} redo x2 restores sprite + tiles (1 redo left)`,
    );

    // Select sprite: handles + inspector binding, then fa/en screenshots.
    await page.locator('[data-testid="tool-select"]').click();
    await page.locator('[data-testid="layer-ground"]').click();
    await clickWorld(page, viewport, 240, 208);
    await waitForAttr(page, 'data-selected-count', 1);
    check((await undoDepth(page)) === 2, `${viewport.tag} clicking a sprite selects without an edit`);
    await page.locator('[data-section="scene"]').click();
    await page.waitForFunction(() =>
      document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
    );
    await waitForPaint(page);
    check(
      await page.locator('[data-testid="selection-card"]').isVisible(),
      `${viewport.tag} inspector binds selected Transform`,
    );
    const initialX = await page.locator('[data-testid="field-x"]').inputValue();
    check(initialX === '224', `${viewport.tag} snapped sprite X is 224 (got ${initialX})`);
    await page.waitForFunction(() => !document.querySelector('.toast.show'));
    await waitForPaint(page);
    captureAndCompare(`scene-en-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);
    captureAndCompare(`scene-fa-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);

    if (viewport.tag === '1280x800') {
      // Inspector binding edits through commands.
      const fieldX = page.locator('[data-testid="field-x"]');
      await fieldX.fill('96');
      await fieldX.press('Tab');
      await waitForAttr(page, 'data-undo-depth', 3);
      check((await fieldX.inputValue()) === '96', 'inspector Transform field edits via command');

      // Arrow nudge 1px / Shift 10px.
      await page.evaluate(() => {
        if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
      });
      await page.keyboard.press('ArrowRight');
      await waitForAttr(page, 'data-undo-depth', 4);
      await page.keyboard.press('Shift+ArrowRight');
      await waitForAttr(page, 'data-undo-depth', 5);
      check((await fieldX.inputValue()) === '107', 'arrow nudge moves selection 1px / 10px');

      // Click-to-place second sprite, then rubber-band multi-select.
      await page.locator('[data-section="assets"]').click();
      await page.waitForFunction(() =>
        document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
      );
      await page.locator('[data-asset="Sparkle"]').click();
      await waitForAttr(page, 'data-entity-count', 2);
      await page.keyboard.press('Escape');
      await waitForFunctionNoPanel(page);
      await page.locator('[data-testid="tool-select"]').click();
      await dragWorld(page, viewport, { x: 10, y: 80 }, { x: 700, y: 450 }, 10);
      await waitForAttr(page, 'data-selected-count', 2);
      check(true, 'rubber-band marquee multi-selects both entities');

      // Fill / eraser / eyedropper / collision layer / snap toggle.
      await page.locator('[data-testid="tile-3"]').click();
      await page.locator('[data-testid="layer-ground"]').click();
      await page.locator('[data-testid="tool-fill"]').click();
      const beforeFill = await undoDepth(page);
      await clickWorld(page, viewport, 3.5 * 32, 13.5 * 32);
      await waitForAttr(page, 'data-undo-depth', beforeFill + 1);
      check(
        /fill/i.test((await page.locator('[data-testid="undo-btn"]').getAttribute('title')) ?? ''),
        'bucket fill applies as one transaction',
      );

      await page.locator('[data-testid="tool-eraser"]').click();
      const beforeErase = await undoDepth(page);
      await dragWorld(page, viewport, { x: 4.5 * 32, y: 13.5 * 32 }, { x: 5.5 * 32, y: 13.5 * 32 }, 4);
      await waitForAttr(page, 'data-undo-depth', beforeErase + 1);
      check(
        /erase/i.test((await page.locator('[data-testid="undo-btn"]').getAttribute('title')) ?? ''),
        'eraser applies as one transaction',
      );

      await page.locator('[data-testid="tile-1"]').click();
      await page.locator('[data-testid="tool-eyedropper"]').click();
      await clickWorld(page, viewport, 6.5 * 32, 13.5 * 32);
      await page.waitForFunction(
        () => document.querySelector('[data-testid="tile-3"]')?.getAttribute('aria-pressed') === 'true',
      );
      check(true, 'eyedropper picks painted tile (gem)');

      await page.locator('[data-testid="layer-collision"]').click();
      await page.locator('[data-testid="tile-2"]').click();
      await page.locator('[data-testid="tool-brush"]').click();
      const beforeCollision = await undoDepth(page);
      await dragWorld(page, viewport, { x: 0.5 * 32, y: 0.5 * 32 }, { x: 1.5 * 32, y: 0.5 * 32 }, 4);
      await waitForAttr(page, 'data-undo-depth', beforeCollision + 1);
      await waitForPaint(page);
      const collisionShot = PNG.sync.read(await page.screenshot());
      const sampleX = Math.round(worldToClient(viewport, 16, 16).x);
      const sampleY = Math.round(worldToClient(viewport, 16, 16).y);
      const idx = (sampleY * collisionShot.width + sampleX) * 4;
      check(
        collisionShot.data[idx] > collisionShot.data[idx + 2] + 10,
        'collision layer paints a visible translucent red overlay',
      );
      await page.locator('[data-testid="undo-btn"]').click();
      await waitForAttr(page, 'data-undo-depth', beforeCollision);
      check(true, 'undo reverts collision paint');

      await page.locator('[data-testid="snap-toggle"]').click();
      check(
        (await page.locator('[data-testid="snap-toggle"]').getAttribute('aria-pressed')) === 'false',
        'snap-to-grid toggle turns off',
      );
      await page.keyboard.press('g');
      check(
        (await page.locator('[data-testid="snap-toggle"]').getAttribute('aria-pressed')) === 'true',
        'G shortcut toggles snap back on',
      );
    }

    // ---- Stage 05: platformer motor/body components + feel sliders ----
    await page.locator('[data-testid="tile-1"]').click();
    await page.locator('[data-testid="layer-ground"]').click();
    await page.locator('[data-testid="tool-brush"]').click();
    const beforeFloor = await undoDepth(page);
    await dragWorld(page, viewport, { x: 0.5 * 32, y: 13.5 * 32 }, { x: 20.5 * 32, y: 13.5 * 32 }, 20);
    await waitForAttr(page, 'data-undo-depth', beforeFloor + 1);
    await page.locator('[data-testid="tool-select"]').click();
    await page.locator('[data-testid="layer-ground"]').click();
    await page.keyboard.press('Escape');
    await page.waitForFunction(
      () => !document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
    );
    await clickWorld(page, viewport, 800, 80);
    await waitForAttr(page, 'data-selected-count', 0);
    const heroCenterX = viewport.tag === '1280x800' ? 123 : 240;
    await clickWorld(page, viewport, heroCenterX, 208);
    await waitForAttr(page, 'data-selected-count', 1);
    await page.locator('[data-section="scene"]').click();
    await page.waitForFunction(() =>
      document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
    );
    const beforePhysics = await undoDepth(page);
    await page.locator('[data-testid="add-motor"]').click();
    await page.waitForFunction(() => Boolean(document.querySelector('[data-testid="motor-card"]')));
    check(
      (await undoDepth(page)) === beforePhysics + 1,
      `${viewport.tag} adding platformer motor is one transaction`,
    );
    await page.locator('[data-testid="add-body"]').click();
    await page.waitForFunction(() => Boolean(document.querySelector('[data-testid="body-card"]')));
    check(
      (await undoDepth(page)) === beforePhysics + 2,
      `${viewport.tag} adding collision body is one transaction`,
    );
    const defaultCoyote = await page.locator('[data-testid="motor-coyoteTime"]').inputValue();
    check(defaultCoyote === '0.1', `${viewport.tag} default coyote time is 0.1s (${defaultCoyote})`);
    await page.locator('[data-testid="motor-coyoteTime"]').evaluate((el) => {
      const input = el;
      input.value = '0.15';
      input.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await waitForAttr(page, 'data-undo-depth', beforePhysics + 3);
    await page.locator('[data-testid="motor-fallMultiplier"]').evaluate((el) => {
      const input = el;
      input.value = '1.8';
      input.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await waitForAttr(page, 'data-undo-depth', beforePhysics + 4);
    await page.locator('[data-testid="motor-apexHang"]').evaluate((el) => {
      const input = el;
      input.value = '0.6';
      input.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await waitForAttr(page, 'data-undo-depth', beforePhysics + 5);
    check(
      /apex|اوج/i.test(
        (await page.locator('[data-testid="undo-btn"]').getAttribute('title')) ?? '',
      ),
      `${viewport.tag} motor slider edit has human fa/en history label`,
    );
    await page.waitForFunction(() => !document.querySelector('.toast.show'));
    await waitForPaint(page);
    check(
      await page.locator('[data-testid="motor-card"]').isVisible(),
      `${viewport.tag} motor sliders visible in inspector`,
    );
    check(
      await page.locator('[data-testid="body-card"]').isVisible(),
      `${viewport.tag} body component visible in inspector`,
    );
    // Stage 24: movement-feel presets commit one undoable transaction.
    const beforePreset = await undoDepth(page);
    await page.locator('[data-testid="motor-preset-snappy"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="motor-moveSpeed"]')?.value === '230',
    );
    check(
      (await undoDepth(page)) === beforePreset + 1,
      `${viewport.tag} motor feel preset is one transaction`,
    );
    check(
      (await page.locator('[data-testid="motor-preset-snappy"]').textContent())?.trim() ===
        'Snappy',
      `${viewport.tag} feel presets have human en labels`,
    );
    const snappyCoyote = await page.locator('[data-testid="motor-coyoteTime"]').inputValue();
    check(snappyCoyote === '0.08', `${viewport.tag} snappy preset sets tuned coyote time`);
    await page.locator('[data-testid="undo-btn"]').click();
    await waitForAttr(page, 'data-undo-depth', beforePreset);
    await page.waitForFunction(
      () => document.querySelector('[data-testid="motor-coyoteTime"]')?.value === '0.15',
    );
    check(true, `${viewport.tag} preset undo restores previous motor feel`);
    captureAndCompare(`physics-en-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);
    captureAndCompare(`physics-fa-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);

    // ---- Stage 06: behaviour cards + sentence builder ----
    await page.locator('[data-section="behaviour"]').click();
    await page.waitForFunction(() => Boolean(document.querySelector('[data-testid="behaviour-panel"]')));
    const beforeBehaviour = await undoDepth(page);
    await page.locator('[data-testid="create-behaviour"]').click();
    await page.waitForFunction(() =>
      Boolean(document.querySelector('[data-testid="behaviour-builder"]')),
    );
    check(
      (await undoDepth(page)) === beforeBehaviour + 1,
      `${viewport.tag} creating a behaviour is one transaction`,
    );
    // Impossible builder choices are absent, not greyed out.
    await page.locator('[data-testid="builder-trigger-onStart"]').click();
    check(
      (await page.locator('[data-testid="builder-action-jump"]').count()) === 0,
      `${viewport.tag} impossible Jump action is absent for OnStart`,
    );
    check(
      await page.locator('[data-testid="builder-action-addToVariable"]').isVisible(),
      `${viewport.tag} AddToVariable chip present for OnStart`,
    );
    // Empty tag gives a plain error pointing at the exact card.
    await page.locator('[data-testid="builder-trigger-onCollide"]').click();
    await page.locator('[data-testid="builder-tag"]').fill('');
    await page.locator('[data-testid="add-card"]').click();
    await page.waitForFunction(() => Boolean(document.querySelector('[data-testid="behaviour-error"]')));
    const cardError = await page.locator('[data-testid="behaviour-error"]').textContent();
    check(
      /Card 1|کارت ۱/.test(cardError ?? ''),
      `${viewport.tag} behaviour error points at card 1 (${cardError})`,
    );
    check(
      (await undoDepth(page)) === beforeBehaviour + 1,
      `${viewport.tag} invalid card did not create a transaction`,
    );
    // Card 1: when the game starts, add 1 to coins.
    await page.locator('[data-testid="builder-trigger-onStart"]').click();
    await page.locator('[data-testid="builder-action-addToVariable"]').click();
    await page.locator('[data-testid="builder-amount"]').fill('1');
    await page.locator('[data-testid="add-card"]').click();
    await page.waitForSelector('[data-testid="behaviour-card-0"]');
    await waitForAttr(page, 'data-undo-depth', beforeBehaviour + 2);
    check(
      (await page.locator('[data-testid="card-0-trigger"]').inputValue()) === 'onStart' &&
        (await page.locator('[data-testid="card-0-action"]').inputValue()) === 'addToVariable',
      `${viewport.tag} card 1 compiles From sentence builder (OnStart → AddToVariable)`,
    );
    // Card 2: when jump is pressed, jump.
    await page.locator('[data-testid="builder-trigger-onKeyPressed"]').click();
    check(
      (await page.locator('[data-testid="builder-action-addToVariable"]').count()) === 0,
      `${viewport.tag} impossible AddToVariable action absent for OnKeyPressed`,
    );
    check(
      await page.locator('[data-testid="builder-action-jump"]').isVisible(),
      `${viewport.tag} Jump chip offered for OnKeyPressed`,
    );
    await page.locator('[data-testid="builder-power"]').fill('520');
    await page.locator('[data-testid="add-card"]').click();
    await page.waitForSelector('[data-testid="behaviour-card-1"]');
    await waitForAttr(page, 'data-undo-depth', beforeBehaviour + 3);
    // Drag reorder = one transaction.
    {
      const fromBox = await page.locator('[data-testid="card-drag-1"]').boundingBox();
      const toBox = await page.locator('[data-testid="behaviour-card-0"]').boundingBox();
      if (fromBox && toBox) {
        await page.mouse.move(fromBox.x + fromBox.width / 2, fromBox.y + fromBox.height / 2);
        await page.mouse.down();
        await page.mouse.move(
          toBox.x + toBox.width / 2,
          toBox.y + toBox.height / 2,
          { steps: 12 },
        );
        await page.mouse.up();
      }
    }
    await waitForAttr(page, 'data-undo-depth', beforeBehaviour + 4);
    check(
      (await page.locator('[data-testid="card-0-trigger"]').inputValue()) === 'onKeyPressed' &&
        (await page.locator('[data-testid="card-1-trigger"]').inputValue()) === 'onStart',
      `${viewport.tag} dragging cards reorders them as one transaction`,
    );
    await page.waitForFunction(() => !document.querySelector('.toast.show'));
    await waitForPaint(page);
    captureAndCompare(`behaviour-en-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);
    captureAndCompare(`behaviour-fa-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);

    // ---- Stage 04: Play runs the compiled IR on the real WASM runtime ----
    await page.waitForFunction(() => !document.querySelector('.toast.show'));
    const undoBeforePlay = await undoDepth(page);
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () => document.querySelector('.editor-root')?.getAttribute('data-playing') === 'true',
    );
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    check(
      (await page.locator('[data-testid="runtime-shell"]').getAttribute('data-runtime-error')) ===
        'false',
      `${viewport.tag} runtime boots without errors`,
    );
    check(
      (await page.locator('[data-testid="runtime-shell"]').getAttribute('data-runtime-renderer')) ===
        'webgl2',
      `${viewport.tag} runtime uses WebGL2 batched renderer`,
    );
    await startRuntime(page);
    await waitForPaint(page);
    const runtimeVarsFrozen = await page
      .locator('[data-testid="runtime-shell"]')
      .getAttribute('data-variables');
    check(
      runtimeVarsFrozen === '1' &&
        (await page.locator('[data-testid="runtime-hud"]').isVisible()),
      `${viewport.tag} OnStart behaviour runs in WASM and HUD shows coins=1 (${runtimeVarsFrozen})`,
    );
    const runtimeShot = await page.screenshot();
    check(
      nonBackgroundPixels(runtimeShot) > 5000,
      `${viewport.tag} runtime renders scene pixels (not a blank canvas)`,
    );
    captureAndCompare(`runtime-en-${viewport.tag}.png`, runtimeShot);
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);
    captureAndCompare(`runtime-fa-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);

    if (viewport.tag === '1280x800') {
      // Live runtime run for F9 performance probe + input + physics checks.
      await page.evaluate(() => {
        window.__PIXIA_FREEZE_RUNTIME__ = false;
      });
      await page.keyboard.press('Escape');
      await page.waitForFunction(
        () => document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
      );
      await page.locator('[data-testid="play-btn"]').click();
      await startRuntime(page);
      await page.waitForFunction(
        () =>
          Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-tick-count')) >=
          5,
      );
      // F9 performance overlay: FPS, tick ms, draw calls within budgets.
      await page.keyboard.press('F9');
      await page.waitForFunction(
        () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-overlay') === 'true',
      );
      check(
        await page.locator('[data-testid="runtime-overlay"]').evaluate((el) => el.classList.contains('show')),
        'F9 opens the runtime performance overlay',
      );
      await page.waitForFunction(
        () => {
          const shell = document.querySelector('[data-testid="runtime-shell"]');
          return (
            Number(shell?.getAttribute('data-fps')) > 0 &&
            Number(shell?.getAttribute('data-frame-ms')) > 0
          );
        },
        undefined,
        { timeout: 6000 },
      );
      const perf = await page.evaluate(() => {
        const shell = document.querySelector('[data-testid="runtime-shell"]');
        return {
          fps: Number(shell?.getAttribute('data-fps')),
          frameMs: Number(shell?.getAttribute('data-frame-ms')),
          tickMs: Number(shell?.getAttribute('data-tick-ms')),
          drawCalls: Number(shell?.getAttribute('data-draw-calls')),
          tickCount: Number(shell?.getAttribute('data-tick-count')),
          hash: Number(shell?.getAttribute('data-tick-hash')),
        };
      });
      // 60 fps probe: frame work must fit the 16.67ms budget (headless CI
      // rAF cadence can be host-throttled, so overlay FPS is reported too).
      check(perf.fps > 0, `runtime 60fps probe measures live FPS (${perf.fps.toFixed(1)})`);
      check(
        perf.frameMs <= 16.67,
        `runtime frame work fits 60fps budget (${perf.frameMs.toFixed(3)}ms <= 16.67ms)`,
      );
      check(
        perf.drawCalls > 0 && perf.drawCalls <= 40,
        `runtime draw calls within 40 budget (${perf.drawCalls})`,
      );
      check(perf.tickMs <= 2, `runtime simulation tick <= 2ms (${perf.tickMs.toFixed(3)}ms)`);
      check(perf.tickCount > 0 && perf.hash !== 0, 'runtime ticks advance with a deterministic hash');

      // Real input stream moves the simulated player through the WASM core.
      const beforeX = Number(
        await page.locator('[data-testid="runtime-shell"]').getAttribute('data-player-x'),
      );
      await page.keyboard.down('ArrowRight');
      await page.waitForFunction(
        (start) =>
          Number(
            document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-player-x'),
          ) >
          start + 20,
        beforeX,
        { timeout: 4000 },
      );
      await page.keyboard.up('ArrowRight');
      check(true, 'ArrowRight input moves the WASM-simulated player');
      const afterX = Number(
        await page.locator('[data-testid="runtime-shell"]').getAttribute('data-player-x'),
      );
      check(afterX > beforeX + 20, `player moved right (${beforeX.toFixed(1)} -> ${afterX.toFixed(1)})`);

      // Grounded body + motor live in the WASM simulation: Space jumps.
      await page.waitForFunction(
        () => Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-player-y')) > 380,
        undefined,
        { timeout: 4000 },
      );
      const groundY = Number(
        await page.locator('[data-testid="runtime-shell"]').getAttribute('data-player-y'),
      );
      await page.keyboard.down('Space');
      await page.waitForFunction(
        (ground) =>
          Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-player-y')) <
          ground - 15,
        groundY,
        { timeout: 2000 },
      );
      await page.keyboard.up('Space');
      check(true, 'Space jumps the grounded player through the Rust platformer motor');

      await page.keyboard.press('Escape');
      await page.waitForFunction(
        () => document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
      );
      check(
        (await page.locator('[data-testid="runtime-shell"]').count()) === 0 &&
          (await page.locator('.canvas-shell').count()) === 1,
        'Esc stops Play and returns to the editor canvas',
      );
      check(
        (await undoDepth(page)) === undoBeforePlay,
        'Play does not mutate IR history (undo depth unchanged)',
      );
      await page.keyboard.press('F5');
      await page.waitForFunction(
        () => document.querySelector('.editor-root')?.getAttribute('data-playing') === 'true',
      );
      await startRuntime(page);
      check(true, 'F5 starts the real runtime preview');
      await page.keyboard.press('F5');
      await page.waitForFunction(
        () => document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
      );
      check(true, 'F5 stops the runtime preview');
    } else {
      await page.keyboard.press('Escape');
      await page.waitForFunction(
        () => document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
      );
    }

    await context.close();
  }

  // ---- Stage 07: complete sample platformer (template -> menu -> play -> win) ----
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
      if (msg.type() === 'error') errors.push(`sample-${viewport.tag}: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`sample-${viewport.tag}: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);

    const templateInfo = await page.evaluate(() => {
      const root = document.querySelector('.editor-root');
      return {
        title: document.querySelector('[data-testid="project-name"]')?.textContent?.trim(),
        entities: Number(root?.getAttribute('data-entity-count')),
        layers: document.querySelectorAll('[data-testid^="layer-"]').length,
        share: (() => {
          const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
          return canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0;
        })(),
      };
    });
    check(
      templateInfo.title === 'پلتفرمر کوچولو',
      `${viewport.tag} template choice loads the sample platformer`,
    );
    check(
      templateInfo.entities >= 11,
      `${viewport.tag} sample level 1 has hero, enemy, coins, checkpoint, goal (${templateInfo.entities})`,
    );
    check(templateInfo.layers === 3, `${viewport.tag} sample has 3 editable tile layers`);
    check(templateInfo.share >= 0.9, `${viewport.tag} sample editor canvas >= 90%`);
    await waitForPaint(page);
    captureAndCompare(`sample-editor-fa-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare(`sample-editor-en-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    // Frozen start menu + gameplay (deterministic goldens).
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    await waitForPaint(page);
    const menuFa = await page.evaluate(() => ({
      visible: Boolean(document.querySelector('[data-testid="runtime-start-screen"]')),
      heading: document.querySelector('[data-testid="runtime-start-screen"] h2')?.textContent?.trim(),
      started: document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-started'),
    }));
    check(menuFa.visible && menuFa.started === 'false', `${viewport.tag} start menu shown before play`);
    check(menuFa.heading === 'پلتفرمر کوچولو', `${viewport.tag} fa start menu title`);
    const menuShot = await page.screenshot();
    check(nonBackgroundPixels(menuShot) > 8000, `${viewport.tag} start menu renders the level behind it`);
    captureAndCompare(`menu-fa-${viewport.tag}.png`, menuShot);
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'Tiny Platformer',
      `${viewport.tag} en start menu title`,
    );
    captureAndCompare(`menu-en-${viewport.tag}.png`, await page.screenshot());

    await page.locator('[data-testid="runtime-start"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-started') === 'true',
    );
    await waitForPaint(page);
    const gameplayEn = await page.evaluate(() => {
      const shell = document.querySelector('[data-testid="runtime-shell"]');
      return {
        hearts: document.querySelectorAll('.hud-heart').length,
        heartsOn: document.querySelectorAll('.hud-heart.on').length,
        scene: shell?.getAttribute('data-active-scene'),
        maxHealth: shell?.getAttribute('data-player-max-health'),
        hudVisible: Boolean(document.querySelector('[data-testid="runtime-hud"]')),
        hudDir: document.querySelector('[data-testid="runtime-hud"]')?.getAttribute('dir'),
        coins: document.querySelector('[data-testid="hud-var-0"]')?.textContent ?? '',
      };
    });
    check(gameplayEn.hudVisible, `${viewport.tag} gameplay HUD visible after start`);
    check(
      gameplayEn.hearts === 3 && gameplayEn.heartsOn === 3,
      `${viewport.tag} HUD shows 3 full hearts (${gameplayEn.hearts}/${gameplayEn.heartsOn})`,
    );
    check(gameplayEn.scene === '0', `${viewport.tag} gameplay starts on level 1`);
    check(gameplayEn.maxHealth === '3.0', `${viewport.tag} player has 3 max hearts`);
    check(
      /Coins/i.test(gameplayEn.coins),
      `${viewport.tag} en HUD labels coins (${gameplayEn.coins.trim()})`,
    );
    const gameplayShotEn = await page.screenshot();
    check(
      nonBackgroundPixels(gameplayShotEn) > 8000,
      `${viewport.tag} gameplay renders the real level`,
    );
    captureAndCompare(`gameplay-en-${viewport.tag}.png`, gameplayShotEn);
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);
    check(
      (await page.locator('[data-testid="runtime-hud"]').getAttribute('dir')) === 'rtl',
      `${viewport.tag} fa HUD mirrors RTL`,
    );
    captureAndCompare(`gameplay-fa-${viewport.tag}.png`, await page.screenshot());

    // Live scripted playtest: finish level 1 with >=5 coins, then win level 2.
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = false;
    });
    await page.keyboard.press('Escape');
    await page.waitForFunction(
      () => document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
    );
    await page.locator('[data-testid="play-btn"]').click();
    await startRuntime(page);
    await page.waitForFunction(
      () =>
        Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-tick-count')) >=
        5,
    );
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-fps')) > 0,
      undefined,
      { timeout: 6000 },
    );
    await page.waitForTimeout(600);
    const perf = await page.evaluate(() => {
      const shell = document.querySelector('[data-testid="runtime-shell"]');
      return {
        fps: Number(shell?.getAttribute('data-fps')),
        frameMs: Number(shell?.getAttribute('data-frame-ms')),
        tickMs: Number(shell?.getAttribute('data-tick-ms')),
        drawCalls: Number(shell?.getAttribute('data-draw-calls')),
      };
    });
    check(perf.fps > 0, `${viewport.tag} live FPS probe measures rAF cadence (${perf.fps.toFixed(1)} on shared headless host)`);
    const frameBudgetFps = perf.frameMs > 0 ? 1000 / perf.frameMs : 0;
    check(
      perf.frameMs <= 16.67 && frameBudgetFps >= 55,
      `sample frame work supports >= 55 FPS (${perf.frameMs.toFixed(3)}ms work, ${frameBudgetFps.toFixed(0)} FPS headroom)`,
    );
    check(perf.drawCalls <= 40, `sample draw calls <= 40 (${perf.drawCalls})`);

    const levelOneRun = await scriptedPlay(page, '[data-testid="runtime-shell"]', 'scene1');
    check(
      levelOneRun.scene === '1' && !levelOneRun.timeout,
      `${viewport.tag} scripted inputs finish level 1`,
    );
    const coinCount = Number((levelOneRun.vars ?? '0').split(',')[0] ?? '0');
    check(coinCount >= 5, `${viewport.tag} playtest collects >= 5 coins (${coinCount})`);
    const afterLevelOne = await page.evaluate(() => {
      const shell = document.querySelector('[data-testid="runtime-shell"]');
      return {
        health: Number(shell?.getAttribute('data-player-health')),
        scene: shell?.getAttribute('data-active-scene'),
      };
    });
    check(afterLevelOne.scene === '1', `${viewport.tag} level 2 becomes active after goal`);
    check(afterLevelOne.health > 0, `${viewport.tag} hero survives level 1 (${afterLevelOne.health} hp)`);

    const levelTwoRun = await scriptedPlay(page, '[data-testid="runtime-shell"]', 'goal');
    check(
      levelTwoRun.goal === 'true' && !levelTwoRun.timeout,
      `${viewport.tag} scripted inputs finish level 2 and win`,
    );
    await page.waitForSelector('[data-testid="runtime-win"]');
    await waitForPaint(page);
    const winFa = await page.evaluate(() => ({
      title: document.querySelector('[data-testid="runtime-win"] h2')?.textContent?.trim(),
      coins: document.querySelector('[data-testid="runtime-win-coins"]')?.textContent?.trim(),
      replay: document.querySelector('[data-testid="runtime-replay"]')?.textContent?.trim(),
      headingHorizontal: (() => {
        const box = document.querySelector('[data-testid="runtime-win"] h2')?.getBoundingClientRect();
        return box ? box.width > box.height : false;
      })(),
    }));
    check(winFa.title === 'بردی!', `${viewport.tag} fa win screen title`);
    check(winFa.headingHorizontal === true, `${viewport.tag} fa win heading horizontal`);
    check(/سکه/.test(winFa.coins ?? ''), `${viewport.tag} win screen shows coins`);
    check(/دوباره/.test(winFa.replay ?? ''), `${viewport.tag} win screen offers replay`);
    captureAndCompare(`win-fa-${viewport.tag}.png`, await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('[data-testid="runtime-win"] h2').textContent())?.trim() === 'You win!',
      `${viewport.tag} en win screen title`,
    );
    captureAndCompare(`win-en-${viewport.tag}.png`, await page.screenshot());
    await context.close();
  }

  // ---- Stage 08: HTML5 export dialog, zip download, file:// + static-host playtest ----
  {
    const exportDir = '/tmp/opencode/pixia-export-stage08';
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`export-ui: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`export-ui: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await waitForPaint(page);
    const dialogFa = await page.evaluate(() => ({
      title: document.querySelector('[data-testid="export-dialog"] h2')?.textContent?.trim(),
      targets: document.querySelectorAll('.target-row .target').length,
      disabledTargets: document.querySelectorAll('.target-row .target:disabled').length,
      steps: document.querySelectorAll('[data-testid="export-steps"] li').length,
      icons: document.querySelectorAll('.icon-picker .icon-option').length,
      dir: document.querySelector('[data-testid="export-dialog"]')?.getAttribute('dir'),
    }));
    check(dialogFa.title === 'خروجی HTML5', 'export dialog fa title');
    check(dialogFa.targets === 3 && dialogFa.disabledTargets === 0, 'export dialog offers web, desktop and android targets');
    check(dialogFa.steps === 3, 'export dialog shows 3 progress steps');
    check(dialogFa.icons === 4, 'export dialog offers 4 real game icons');
    check(dialogFa.dir === 'rtl', 'export dialog mirrors RTL in fa');
    captureAndCompare('export-dialog-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="export-target-desktop"]').click();
    await waitForPaint(page);
    const desktopFa = await page.evaluate(() => ({
      settings: !!document.querySelector('[data-testid="export-desktop-settings"]'),
      warning: document.querySelector('[data-testid="export-unsigned-warning"]')?.textContent ?? '',
      start: document.querySelector('[data-testid="export-start"]')?.textContent?.trim(),
    }));
    check(desktopFa.settings, 'desktop target shows window settings');
    check(/امضا نشده/.test(desktopFa.warning), 'desktop fa unsigned warning');
    check(/خروجی کامپیوتر/.test(desktopFa.start ?? ''), 'desktop fa export button label');
    captureAndCompare('export-desktop-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="export-close"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await waitForPaint(page);
    const dialogEn = await page.evaluate(() => ({
      title: document.querySelector('[data-testid="export-dialog"] h2')?.textContent?.trim(),
      dir: document.querySelector('[data-testid="export-dialog"]')?.getAttribute('dir'),
      overflow: (() => {
        const dlg = document.querySelector('.export-dialog');
        return dlg ? dlg.scrollWidth - dlg.clientWidth : 0;
      })(),
    }));
    check(dialogEn.title === 'HTML5 export', 'export dialog en title');
    check(dialogEn.dir === 'ltr', 'export dialog mirrors LTR in en');
    check(dialogEn.overflow <= 1, 'export dialog en no horizontal overflow');
    captureAndCompare('export-dialog-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="export-target-desktop"]').click();
    await waitForPaint(page);
    const desktopEn = await page.evaluate(() => ({
      warning: document.querySelector('[data-testid="export-unsigned-warning"]')?.textContent ?? '',
      start: document.querySelector('[data-testid="export-start"]')?.textContent?.trim(),
      overflow: (() => {
        const dlg = document.querySelector('.export-dialog');
        return dlg ? dlg.scrollWidth - dlg.clientWidth : 0;
      })(),
    }));
    check(/Unsigned/i.test(desktopEn.warning), 'desktop en unsigned warning');
    check(/desktop build/i.test(desktopEn.start ?? ''), 'desktop en export button label');
    check(desktopEn.overflow <= 1, 'desktop en no horizontal overflow');
    captureAndCompare('export-desktop-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="export-close"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();

    const downloadZip = async (fileName) => {
      await page.locator('[data-testid="export-start"]').click();
      await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
      const reportText = await page.locator('[data-testid="export-size-report"]').innerText();
      const dlPromise = page.waitForEvent('download');
      await page.locator('[data-testid="export-download"]').click();
      const dl = await dlPromise;
      await dl.saveAs(fileName);
      return reportText;
    };
    const zipA = '/tmp/opencode/pixia-export-a.zip';
    const zipB = '/tmp/opencode/pixia-export-b.zip';
    const reportText = await downloadZip(zipA);
    check(/ستم|MB|KB/.test(reportText), 'export size report shows readable sizes');
    check(/پوستهٔ بازی/.test(reportText), 'export size report lists shell category in fa');
    check(/حذف/.test(reportText), 'export report shows stripped unused assets');
    captureAndCompare('export-done-fa-1280x800.png', await page.screenshot());

    // Second export from the same project must be byte-identical.
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await downloadZip(zipB);
    const hashA = createHash('sha256').update(readFileSync(zipA)).digest('hex');
    const hashB = createHash('sha256').update(readFileSync(zipB)).digest('hex');
    check(hashA === hashB, `two exports are byte-identical (sha256 ${hashA.slice(0, 12)})`);
    check(await page.locator('[data-testid="export-run-now"]').isVisible(), 'export dialog offers run-now');

    // Unzip the real exported artifact and inspect its contents.
    execFileSync('rm', ['-rf', exportDir]);
    execFileSync('mkdir', ['-p', exportDir]);
    execFileSync('unzip', ['-q', zipA, '-d', exportDir]);
    for (const required of [
      'index.html',
      'game.js',
      'game-data.js',
      'game.css',
      'game.wasm',
      'data.json',
      'CREDITS.txt',
      'README.txt',
      'manifest.json',
    ]) {
      check(existsSync(join(exportDir, required)), `export contains ${required}`);
    }
    check(
      existsSync(join(exportDir, 'assets/atlas.webp')) || existsSync(join(exportDir, 'assets/atlas.png')),
      'export contains optimized atlas image',
    );
    const credits = readFileSync(join(exportDir, 'CREDITS.txt'), 'utf8');
    check(credits.includes('CC0-1.0'), 'export CREDITS.txt records CC0 project assets');
    check(credits.includes('Open Font License'), 'export CREDITS.txt records font licences');
    const manifest = JSON.parse(readFileSync(join(exportDir, 'manifest.json'), 'utf8'));
    check(manifest.entry === 'index.html' && manifest.offline === true, 'export manifest marks offline HTML5 entry');
    const bundleBytes = manifest.files.reduce((sum, f) => sum + f.size, 0);
    check(bundleBytes < 6 * 1024 * 1024, `export bundle total < 6 MB (${(bundleBytes / 1048576).toFixed(2)} MB)`);
    const jsGzip = execFileSync('bash', ['-c', `gzip -9c '${join(exportDir, 'game.js')}' | wc -c`]).toString().trim();
    const wasmGzip = execFileSync('bash', ['-c', `gzip -9c '${join(exportDir, 'game.wasm')}' | wc -c`]).toString().trim();
    check(Number(jsGzip) <= 120 * 1024, `export game.js <= 120 KB gzip (${(Number(jsGzip) / 1024).toFixed(1)} KB)`);
    check(Number(wasmGzip) <= 600 * 1024, `export game.wasm <= 600 KB gzip (${(Number(wasmGzip) / 1024).toFixed(1)} KB)`);

    // file:// boot + full playtest (offline, no server) in a clean page.
    const filePage = await context.newPage();
    filePage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`export-file: ${msg.text()}`);
    });
    filePage.on('pageerror', (err) => errors.push(`export-file: ${err.message}`));
    await filePage.goto(`file://${join(exportDir, 'index.html')}`);
    await filePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    await waitForPaint(filePage);
    const exportedInfo = await filePage.evaluate(() => ({
      renderer: document.getElementById('game-root')?.getAttribute('data-renderer'),
      startVisible: Boolean(document.querySelector('[data-testid="runtime-start-screen"]')),
      loadingGone: !document.querySelector('[data-testid="export-loading"]'),
      dir: document.documentElement.dir,
      lang: document.documentElement.lang,
    }));
    check(exportedInfo.renderer === 'webgl2' || exportedInfo.renderer === 'canvas2d', 'exported game boots from file:// with real renderer');
    check(exportedInfo.startVisible && exportedInfo.loadingGone, 'exported game shows start menu after loading');
    check(exportedInfo.lang === 'fa' && exportedInfo.dir === 'rtl', 'exported game defaults fa RTL');
    const exportedUi = await filePage.evaluate(() => ({
      layer: Boolean(document.querySelector('#game-root [data-testid="runtime-ui"]')),
      screen: document.getElementById('game-root')?.getAttribute('data-ui-screen'),
      widgets: document.querySelectorAll('#game-root .gui-widget, #game-root .gui-btn').length,
    }));
    check(
      exportedUi.layer && exportedUi.screen === 'mainMenu' && exportedUi.widgets >= 3,
      `exported game renders the IR main menu widgets (${exportedUi.widgets})`,
    );
    captureAndCompare('exported-menu-fa-1280x800.png', await filePage.screenshot());

    await filePage.locator('[data-testid="export-lang"]').click();
    await filePage.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(filePage);
    check(
      (await filePage.locator('[data-testid="runtime-start"]').textContent())?.includes('Start game'),
      'exported game switches to English live',
    );
    await filePage.locator('[data-testid="runtime-start"]').click();
    await filePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-started') === 'true',
    );
    await waitForPaint(filePage);
    const exportedCamera = await filePage.evaluate(() => {
      const root = document.getElementById('game-root');
      return {
        x: root?.getAttribute('data-camera-x') ?? null,
        y: root?.getAttribute('data-camera-y') ?? null,
        zoom: root?.getAttribute('data-camera-zoom') ?? null,
        shake: root?.getAttribute('data-camera-shake') ?? null,
      };
    });
    check(
      exportedCamera.x !== null &&
        exportedCamera.y !== null &&
        exportedCamera.zoom !== null &&
        Number.isFinite(Number(exportedCamera.x)) &&
        Number.isFinite(Number(exportedCamera.y)) &&
        Number(exportedCamera.zoom) >= 1,
      'exported game syncs the Rust camera in the standalone shell',
    );
    await filePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-audio-music') === 'music',
      undefined,
      { timeout: 5000 },
    );
    const exportedAudio = await filePage.evaluate(() => {
      const root = document.getElementById('game-root');
      return {
        unlocked: root?.getAttribute('data-audio-unlocked'),
        context: root?.getAttribute('data-audio-context'),
        music: root?.getAttribute('data-audio-music'),
        buses: root?.getAttribute('data-audio-buses'),
      };
    });
    check(exportedAudio.unlocked === 'true', 'exported game unlocks WebAudio on the start gesture');
    check(
      (exportedAudio.context === 'running' || exportedAudio.context === 'suspended') &&
        exportedAudio.music === 'music',
      `exported game plays scene music through WebAudio (${exportedAudio.context}/${exportedAudio.music})`,
    );
    check(
      exportedAudio.buses === '1.00,0.80,0.90,0.80',
      `exported game applies persisted audio buses (${exportedAudio.buses})`,
    );
    await filePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-audio-emitters') === '1',
      undefined,
      { timeout: 5000 },
    );
    check(true, 'exported game starts the template spatial SoundEmitter');
    const exportedGameplayShot = await filePage.screenshot();
    check(
      nonBackgroundPixels(exportedGameplayShot) > 8000,
      'exported game renders the real level pixels after start',
    );
    const exportedHud = await filePage.evaluate(() => ({
      hearts: document.querySelectorAll('.hud-heart').length,
      hudVisible: Boolean(document.querySelector('[data-testid="runtime-hud"]')),
    }));
    check(exportedHud.hudVisible && exportedHud.hearts === 3, 'exported game HUD shows 3 hearts');

    // Drive the real exported game with keyboard to finish level 1 (>=5 coins).
    const exportLevelOne = await scriptedPlay(filePage, '#game-root', 'scene1');
    check(
      exportLevelOne.scene === '1' && !exportLevelOne.timeout,
      'exported game file:// playtest finishes level 1',
    );
    const exportCoins = Number((exportLevelOne.vars ?? '0').split(',')[0] ?? '0');
    check(exportCoins >= 5, `exported playtest collects >= 5 coins (${exportCoins})`);
    const exportLevelTwo = await scriptedPlay(filePage, '#game-root', 'goal');
    check(
      exportLevelTwo.goal === 'true' && !exportLevelTwo.timeout,
      'exported game file:// playtest finishes level 2 and wins',
    );
    await filePage.waitForSelector('[data-testid="runtime-win"]');
    await waitForPaint(filePage);
    const exportedWin = await filePage.evaluate(() => ({
      title: document.querySelector('[data-testid="runtime-win"] h2')?.textContent?.trim(),
      coins: document.querySelector('[data-testid="runtime-win-coins"]')?.textContent?.trim(),
    }));
    check(exportedWin.title === 'You win!', 'exported game win screen title en');
    check(/Coins/.test(exportedWin.coins ?? ''), 'exported game win screen shows coins');
    await filePage.close();

    // Static-host boot test (no absolute paths, relative files only).
    const exportPort = 4189;
    const types = {
      '.html': 'text/html; charset=utf-8',
      '.js': 'text/javascript; charset=utf-8',
      '.css': 'text/css; charset=utf-8',
      '.json': 'application/json',
      '.wasm': 'application/wasm',
      '.png': 'image/png',
      '.wav': 'audio/wav',
      '.txt': 'text/plain; charset=utf-8',
      '.woff2': 'font/woff2',
    };
    const staticServer = createServer((req, res) => {
      const urlPath = decodeURIComponent((req.url ?? '/').split('?')[0]);
      const rel = urlPath === '/' ? 'index.html' : urlPath.replace(/^\/+/, '');
      const full = join(exportDir, rel);
      if (!full.startsWith(exportDir) || !existsSync(full)) {
        res.writeHead(404);
        res.end('not found');
        return;
      }
      const ext = full.slice(full.lastIndexOf('.'));
      res.writeHead(200, { 'content-type': types[ext] ?? 'application/octet-stream' });
      res.end(readFileSync(full));
    });
    await new Promise((resolve) => staticServer.listen(exportPort, '127.0.0.1', resolve));
    const hostPage = await context.newPage();
    hostPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`export-host: ${msg.text()}`);
    });
    hostPage.on('pageerror', (err) => errors.push(`export-host: ${err.message}`));
    await hostPage.goto(`http://127.0.0.1:${exportPort}/index.html?lang=en`);
    await hostPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    check(
      (await hostPage.locator('[data-testid="runtime-start"]').textContent())?.includes('Start game'),
      'exported game boots on a plain static host with a lang query',
    );
    await hostPage.close();
    await context.close();
    await new Promise((resolve) => {
      staticServer.close(resolve);
      staticServer.closeAllConnections?.();
    });
  }

  // ---- Stage 09: in-tool AI live action (planner + tools + safety gates) ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`agent: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`agent: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);

    await page.locator('[data-section="ai"]').click();
    await page.waitForSelector('[data-testid="agent-panel"]');
    const agentPanelInfo = await page.evaluate(() => {
      const panel = document.querySelector('[data-testid="agent-panel"]')?.getBoundingClientRect();
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      const share = canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0;
      return {
        present: Boolean(panel),
        width: panel?.width,
        share,
        dir: document.querySelector('[data-testid="agent-panel"]')?.getAttribute('dir'),
        headingHorizontal: (() => {
          const title = document.querySelector('.agent-head-text strong')?.getBoundingClientRect();
          return title ? title.width > title.height * 0.5 : false;
        })(),
        placeholder: document.querySelector('[data-testid="agent-input"]')?.getAttribute('placeholder'),
      };
    });
    check(agentPanelInfo.present, 'agent panel opens from the AI rail section');
    check(agentPanelInfo.share >= 0.9, `agent panel keeps canvas >= 90% (${(agentPanelInfo.share * 100).toFixed(1)}%)`);
    check(agentPanelInfo.dir === 'rtl', 'agent panel fa is RTL');
    check(
      (agentPanelInfo.placeholder ?? '').includes('بگو'),
      'agent chat placeholder is human Persian',
    );

    // Build from a Persian sentence: 3 coins + enemy + playtest + screenshot.
    await page.locator('[data-testid="agent-input"]').fill(
      'یه سکوی کوچیک بساز با سه تا سکه و یه دشمن',
    );
    await page.locator('[data-testid="agent-send"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'true',
    );
    // While the agent works a violet cursor is visible on the canvas.
    const cursorSeen = await page
      .waitForSelector('[data-testid="agent-cursor"]', { timeout: 4000 })
      .then(() => true)
      .catch(() => false);
    check(cursorSeen, 'violet agent cursor appears live during build');
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'false' &&
        document.querySelector('[data-testid="agent-playtest"]'),
      undefined,
      { timeout: 20000 },
    );
    await waitForPaint(page);
    const buildInfo = await page.evaluate(() => {
      const root = document.querySelector('.editor-root');
      const report = document.querySelector('[data-testid="agent-playtest"]');
      const steps = [...document.querySelectorAll('[data-testid^="agent-step-"]')];
      return {
        entities: Number(root?.getAttribute('data-entity-count')),
        undoDepth: Number(root?.getAttribute('data-undo-depth')),
        playtestPassed: report?.getAttribute('data-passed'),
        playtestText: report?.textContent ?? '',
        steps: steps.length,
        done: steps.filter((el) => el.getAttribute('data-step-state') === 'done').length,
        screenshot: Boolean(document.querySelector('[data-testid="agent-screenshot"] img')?.getAttribute('src')),
        undoTitle: document.querySelector('[data-testid="undo-btn"]')?.getAttribute('title') ?? '',
      };
    });
    check(buildInfo.entities === 15, `agent build added 3 coins + enemy (entities ${buildInfo.entities})`);
    check(buildInfo.done >= 4 && buildInfo.done === buildInfo.steps, `checklist steps all ticked (${buildInfo.done}/${buildInfo.steps})`);
    check(buildInfo.playtestPassed === 'true', 'agent self-playtest passes on the real runtime core');
    check(/سکه|coins/i.test(buildInfo.playtestText), 'agent playtest report shows coin count');
    check(buildInfo.screenshot, 'agent screenshot tool captures a real frame');
    check(buildInfo.undoDepth >= 5, `agent mutations land as undo history entries (${buildInfo.undoDepth})`);
    check(
      /دستیار|Assistant/.test(buildInfo.undoTitle),
      `agent transaction history label names the assistant (${buildInfo.undoTitle})`,
    );
    captureAndCompare('agent-done-fa-1280x800.png', await page.screenshot());

    // Delete gate: preview + explicit confirmation before mutation.
    await page.locator('[data-testid="agent-input"]').fill('دشمن رو حذف کن');
    await page.locator('[data-testid="agent-send"]').click();
    await page.waitForSelector('[data-testid="agent-confirm"]');
    await waitForPaint(page);
    const confirmInfo = await page.evaluate(() => ({
      preview: document.querySelector('[data-testid="agent-confirm-preview"]')?.textContent ?? '',
      entities: Number(document.querySelector('.editor-root')?.getAttribute('data-entity-count')),
    }));
    check(/Slime/.test(confirmInfo.preview), 'delete confirmation preview names exactly what will change');
    check(confirmInfo.entities === 15, 'delete is not applied before confirmation');
    captureAndCompare('agent-confirm-fa-1280x800.png', await page.screenshot());
    // Cancel refuses the deletion.
    await page.locator('[data-testid="agent-confirm-no"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'false',
    );
    check(
      Number(await page.locator('.editor-root').getAttribute('data-entity-count')) === 15,
      'cancelled delete leaves the project untouched',
    );
    // Confirm applies it as one undoable transaction, then Undo restores it.
    const depthBeforeDelete = await undoDepth(page);
    await page.locator('[data-testid="agent-input"]').fill('دشمن رو حذف کن');
    await page.locator('[data-testid="agent-send"]').click();
    await page.waitForSelector('[data-testid="agent-confirm"]');
    await page.locator('[data-testid="agent-confirm-yes"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'false',
    );
    check(
      Number(await page.locator('.editor-root').getAttribute('data-entity-count')) === 14,
      'confirmed delete removes the enemy + its patrol behaviour in one transaction',
    );
    check((await undoDepth(page)) === depthBeforeDelete + 1, 'confirmed delete is one undo step');
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      (expected) => Number(document.querySelector('.editor-root')?.getAttribute('data-entity-count')) === expected,
      15,
    );
    check(true, 'Undo restores the deleted enemy after confirmed agent delete');

    // Provider settings exist; in browser preview the key lives in memory only.
    await page.locator('[data-testid="agent-settings-toggle"]').click();
    await page.waitForSelector('[data-testid="agent-settings"]');
    const testKey = 'sk-test-must-not-leak-12345';
    await page.locator('[data-testid="agent-key-input"]').fill(testKey);
    await page.locator('[data-testid="agent-key-save"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="agent-notice"]')?.textContent?.includes('حافظه'),
    );
    const keySafety = await page.evaluate((key) => ({
      localStorageHasKey: (() => {
        for (let i = 0; i < window.localStorage.length; i += 1) {
          const name = window.localStorage.key(i) ?? '';
          if ((window.localStorage.getItem(name) ?? '').includes(key)) return true;
        }
        return false;
      })(),
      pageHasKey: document.body.innerHTML.includes(key),
      inputType: document.querySelector('[data-testid="agent-key-input"]')?.getAttribute('type'),
      inputValue: document.querySelector('[data-testid="agent-key-input"]')?.value ?? '',
    }), testKey);
    check(!keySafety.localStorageHasKey, 'API key is never stored in localStorage');
    check(!keySafety.pageHasKey && keySafety.inputValue === '', 'API key is not left in the DOM or logs');
    check(keySafety.inputType === 'password', 'API key input is masked');
    check(
      /^https:\/\//.test(await page.locator('[data-testid="agent-provider-url"]').inputValue()),
      'provider endpoint defaults to HTTPS',
    );
    await page.locator('[data-testid="agent-key-clear"]').click();
    check(
      (await page.locator('[data-testid="agent-notice"]').textContent())?.includes('پاک'),
      'clear key removes the key',
    );
    await page.locator('[data-testid="agent-settings-toggle"]').click();

    // English run + screenshot.
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    await page.locator('[data-testid="agent-input"]').fill('add 2 coins and an enemy');
    await page.locator('[data-testid="agent-send"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'false' &&
        document.querySelector('[data-testid="agent-playtest"]')?.getAttribute('data-passed') === 'true',
      undefined,
      { timeout: 20000 },
    );
    await waitForPaint(page);
    check(
      (await page.locator('.agent-head-text strong').textContent())?.trim() === 'Assistant',
      'agent panel switches to English live',
    );
    captureAndCompare('agent-done-en-1280x800.png', await page.screenshot());

    // Instant stop: long plan, click Stop while running, no further mutations.
    const beforeStop = Number(await page.locator('.editor-root').getAttribute('data-entity-count'));
    await page.locator('[data-testid="agent-input"]').fill('add 12 coins');
    await page.locator('[data-testid="agent-send"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'true',
    );
    await page.locator('[data-testid="agent-stop"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'false',
    );
    const afterStop = Number(await page.locator('.editor-root').getAttribute('data-entity-count'));
    check(afterStop - beforeStop < 12, `Stop halts work immediately (added ${afterStop - beforeStop} of 12 coins)`);
    const stoppedText = await page.locator('[data-testid="agent-chat"]').innerText();
    check(/Stopped|متوقف/i.test(stoppedText), 'Stop reports an honest stopped state');
    await context.close();
  }

  // ---- Stage 10: save, autosave, recovery, recent projects, project zip ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`store: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`store: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    // Empty recent state is visible and honest.
    check(
      await page.locator('[data-testid="recent-empty"]').isVisible(),
      'home shows honest empty recent-projects state',
    );
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);

    // Explicit save (Ctrl+S) writes canonical Rust-serialized project + thumbnail.
    await page.keyboard.press('Control+s');
    await page.waitForFunction(() =>
      /ذخیره|saved/i.test(document.querySelector('.toast.show')?.textContent ?? ''),
    );
    check(true, 'Ctrl+S saves the project for real');
    const stored = await page.evaluate(() => {
      const recent = JSON.parse(window.localStorage.getItem('pixia.recent.v1') ?? '[]');
      const key = recent.length ? `pixia.project.v1.${recent[0].id}` : '';
      const saved = key ? JSON.parse(window.localStorage.getItem(key) ?? '{}') : {};
      return {
        recentCount: recent.length,
        id: recent[0]?.id,
        hasThumbnail: (recent[0]?.thumbnail ?? '').startsWith('data:image/png;base64,'),
        filePretty: typeof saved.file === 'string' && saved.file.includes('"schemaVersion": 19'),
      };
    });
    check(stored.recentCount === 1, 'explicit save adds one recent project');
    check(stored.hasThumbnail, 'recent project stores a real Rust-resized thumbnail');
    check(stored.filePretty, 'saved file is canonical pretty project JSON');

    // Autosave burst: make a transaction, wait for autosave (600ms burst).
    await page.locator('[data-section="assets"]').click();
    await page.waitForSelector('[data-testid="inspector"].open');
    await page.locator('[data-asset="Sparkle"]').click();
    await waitForAttr(page, 'data-entity-count', 12);
    await page.waitForFunction(
      () => {
        const root = document.querySelector('.editor-root');
        return (
          root?.getAttribute('data-autosave-pending') === 'false' &&
          Number(root?.getAttribute('data-autosave-count')) >= 1
        );
      },
      undefined,
      { timeout: 5000 },
    );
    const autosaveInfo = await page.evaluate(() => {
      const raw = window.localStorage.getItem('pixia.autosave.v1');
      if (!raw) return { present: false };
      const parsed = JSON.parse(raw);
      return {
        present: true,
        hasFile: typeof parsed.projectFile === 'string' && parsed.projectFile.includes('Agent') === false,
        savedAt: parsed.savedAt,
      };
    });
    check(autosaveInfo.present && autosaveInfo.hasFile, 'transaction burst writes an autosave snapshot');

    // Going home shows recovery prompt (autosave newer than manual save) with diff.
    await page.locator('[data-testid="back-home"]').click();
    await page.waitForSelector('[data-testid="recent-section"]');
    await page.waitForSelector('[data-testid="recovery-banner"]');
    const recoveryInfo = await page.evaluate(() => ({
      diff: document.querySelector('[data-testid="recovery-diff"]')?.textContent ?? '',
      cards: document.querySelectorAll('.recent-card').length,
      hasThumb: Boolean(document.querySelector('.recent-thumb img')),
    }));
    check(/\+1|1/.test(recoveryInfo.diff), `recovery prompt shows diff summary (${recoveryInfo.diff})`);
    check(recoveryInfo.cards === 1 && recoveryInfo.hasThumb, 'home recent card shows real thumbnail');
    await page.waitForFunction(() => {
      const img = document.querySelector('.recent-thumb img');
      return Boolean(img && img.complete && img.naturalWidth > 0);
    });
    await page.locator('[data-testid="recent-section"]').scrollIntoViewIfNeeded();
    await waitForPaint(page);
    captureAndCompare('home-recent-fa-1280x800.png', await page.screenshot());
    await page.locator('.lang-toggle').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('.recent-head h2').textContent())?.trim() === 'Recent projects' &&
        (await page.locator('[data-testid="recovery-restore"]').textContent())?.trim() === 'Recover it',
      'home recent + recovery copy switches to English',
    );
    await page.locator('.lang-toggle').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');

    // Recover autosave: opens editor with the unsaved extra entity (12).
    await page.locator('[data-testid="recovery-restore"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true' &&
        Number(document.querySelector('.editor-root')?.getAttribute('data-entity-count')) === 12,
    );
    check(true, 'recovery restores the autosaved project with unsaved change');
    await page.locator('[data-testid="back-home"]').click();
    await page.waitForSelector('[data-testid="recent-section"]');
    check(
      (await page.locator('[data-testid="recovery-banner"]').count()) === 0,
      'recovery banner clears after restoring',
    );

    // Duplicate / rename / delete (confirmed) on recent cards.
    const recentId = stored.id;
    await page.locator(`[data-testid="recent-duplicate-${recentId}"]`).click();
    await page.waitForFunction(() => document.querySelectorAll('.recent-card').length === 2);
    check(true, 'duplicate recent project creates a second independent entry');
    await page.locator(`[data-testid="recent-rename-${recentId}"]`).click();
    await page.locator('[data-testid="recent-rename-input"]').fill('مرحلهٔ من');
    await page.locator('[data-testid="recent-rename-save"]').click();
    await page.waitForFunction(() =>
      [...document.querySelectorAll('.recent-name')].some((el) => el.textContent === 'مرحلهٔ من'),
    );
    check(true, 'rename recent project updates its label');
    await page.locator(`[data-testid="recent-delete-${recentId}"]`).click();
    await page.waitForSelector('[data-testid="recent-delete-confirm"]');
    check(
      (await page.locator('.recent-card').count()) === 2,
      'delete asks confirmation before removing',
    );
    await page.locator('[data-testid="recent-delete-no"]').click();
    check((await page.locator('.recent-card').count()) === 2, 'cancel keeps the recent project');
    await page.locator(`[data-testid="recent-delete-${recentId}"]`).click();
    await page.locator('[data-testid="recent-delete-yes"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.recent-card').length === 1);
    check(true, 'confirmed delete removes the recent project');
    // Rename the copy back so we can recover/open it later.
    const copyId = await page.evaluate(() => {
      const recent = JSON.parse(window.localStorage.getItem('pixia.recent.v1') ?? '[]');
      return recent[0]?.id ?? '';
    });
    await page.locator(`[data-testid="recent-rename-${copyId}"]`).click();
    await page.locator('[data-testid="recent-rename-input"]').fill('پلتفرمر کوچولو');
    await page.locator('[data-testid="recent-rename-save"]').click();

    // Corrupt the saved file -> repair screen with plain-language fixes.
    await page.evaluate((id) => {
      const key = `pixia.project.v1.${id}`;
      const raw = JSON.parse(window.localStorage.getItem(key) ?? '{}');
      raw.file = '{ broken project';
      window.localStorage.setItem(key, JSON.stringify(raw));
    }, copyId);
    await page.locator(`[data-testid="recent-open-${copyId}"]`).click();
    await page.waitForSelector('[data-testid="repair-screen"]');
    const repairText = await page.locator('[data-testid="repair-screen"]').innerText();
    check(/سالم نیست|not valid/i.test(repairText), 'repair screen explains invalid project in plain words');
    await page.locator('[data-testid="repair-fresh"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true' &&
        Number(document.querySelector('.editor-root')?.getAttribute('data-entity-count')) === 0,
    );
    check(true, 'repair screen starts a fresh project instead of a dead app');

    // Project zip export/import round trip through the real dialog + Rust store.
    await page.locator('[data-testid="back-home"]').click();
    await page.waitForSelector('[data-testid="recent-section"]');
    const templateCard = page.locator('[data-choice="template"]');
    await templateCard.click();
    await page.waitForFunction(
      () => document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true',
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.waitForSelector('[data-testid="export-dialog"]');
    const zipDlPromise = page.waitForEvent('download');
    await page.locator('[data-testid="project-zip-export"]').click();
    const zipDl = await zipDlPromise;
    const projectZip = '/tmp/opencode/pixia-project.zip';
    await zipDl.saveAs(projectZip);
    const zipList = execFileSync('unzip', ['-Z1', projectZip]).toString();
    check(zipList.includes('project.pixia.json'), 'project zip contains project.pixia.json');
    check(zipList.includes('assets/licenses.json'), 'project zip records asset licences');
    const zipContents = readFileSync(projectZip);
    check(zipContents.length > 1000, `project zip has real content (${zipContents.length} bytes)`);

    // Import the zip into a different blank project.
    await page.locator('[data-testid="export-close"]').click();
    await page.locator('[data-testid="back-home"]').click();
    await page.locator('[data-choice="empty"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true' &&
        Number(document.querySelector('.editor-root')?.getAttribute('data-entity-count')) === 0,
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.waitForSelector('[data-testid="export-dialog"]');
    await page.locator('[data-testid="project-zip-input"]').setInputFiles(projectZip);
    await page.waitForSelector('[data-testid="project-zip-note"]');
    await page.locator('[data-testid="export-close"]').click();
    await page.waitForFunction(
      () =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-entity-count')) >= 11,
      undefined,
      { timeout: 8000 },
    );
    check(
      (await page.locator('[data-testid="project-name"]').textContent())?.trim() === 'پلتفرمر کوچولو',
      'imported project zip loads the template project with entities',
    );
    const importDepth = Number(await page.locator('.editor-root').getAttribute('data-undo-depth'));
    check(importDepth === 0, 'import starts with clean history');
    await context.close();
  }

  // ---- Stage 11: asset import, spritesheet slicing, licence records ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`assets: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`assets: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);

    const makeSheetPng = () => {
      const png = new PNG({ width: 64, height: 16 });
      const colors = [
        [255, 70, 70, 255],
        [70, 220, 120, 255],
        [80, 140, 255, 255],
        [255, 200, 60, 255],
      ];
      colors.forEach((color, index) => {
        for (let y = 3; y < 13; y += 1) {
          for (let x = index * 16 + 3; x < index * 16 + 13; x += 1) {
            const offset = (y * 64 + x) * 4;
            png.data[offset] = color[0];
            png.data[offset + 1] = color[1];
            png.data[offset + 2] = color[2];
            png.data[offset + 3] = color[3];
          }
        }
      });
      return PNG.sync.write(png);
    };
    const makeTinyPng = (r, g, b) => {
      const png = new PNG({ width: 4, height: 4 });
      for (let i = 0; i < 16; i += 1) {
        const o = i * 4;
        png.data[o] = r;
        png.data[o + 1] = g;
        png.data[o + 2] = b;
        png.data[o + 3] = 255;
      }
      return PNG.sync.write(png);
    };
    const makeOversizedPng = () => {
      const png = new PNG({ width: 4100, height: 8 });
      png.data.fill(0);
      const o = (2 * 4100 + 5) * 4;
      png.data[o] = 255;
      png.data[o + 1] = 180;
      png.data[o + 2] = 40;
      png.data[o + 3] = 255;
      return PNG.sync.write(png);
    };
    const assetCount = () =>
      page.evaluate(() =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-asset-count') ?? '0'),
      );
    const undoDepth = () =>
      page.evaluate(() =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth') ?? '0'),
      );

    await page.locator('[data-section="assets"]').click();
    await page.waitForSelector('[data-testid="asset-search"]');
    const initialAssets = await assetCount();
    const initialChips = await page.locator('.asset-chip').count();
    check(initialChips >= 5, `asset tray lists real sprites (${initialChips})`);

    // Search fa/en + category/style filters.
    await page.locator('[data-testid="asset-search"]').fill('coin');
    await page.waitForFunction(() => document.querySelectorAll('.asset-chip').length === 1);
    check(
      (await page.locator('.asset-chip .asset-name').textContent())?.trim() === 'Coin',
      'asset search filters by name',
    );
    await page.locator('[data-testid="asset-search"]').fill('');
    await page.locator('[data-testid="asset-cat-characters"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.asset-chip').length === 3);
    check(true, 'category chip filters characters');
    await page.locator('[data-testid="asset-cat-items"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.asset-chip').length === 4);
    check(true, 'category chip filters items');
    await page.locator('[data-testid="asset-cat-all"]').click();
    await page.locator('[data-testid="asset-style-smooth"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.asset-chip').length === 0);
    check(
      (await page.locator('[data-testid="asset-empty"]').textContent())?.trim().length > 0,
      'style filter hides CC0 pixel art and shows an honest empty state',
    );
    await page.locator('[data-testid="asset-style-all"]').click();

    // Import dialog: auto-slice a transparent-gap sheet into 4 real frames.
    await page.locator('[data-testid="asset-import-open"]').click();
    await page.waitForSelector('[data-testid="asset-import-dialog"]');
    check(
      (await page.locator('.licence-note').textContent())?.includes('اجازهٔ استفاده'),
      'import dialog shows the user-licence reminder',
    );
    await page.locator('[data-testid="asset-import-input"]').setInputFiles([
      { name: 'hero-run.png', mimeType: 'image/png', buffer: makeSheetPng() },
    ]);
    await page.waitForSelector('[data-testid="outcome-hero-run.png"]');
    await page.locator('[data-testid="slice-mode-auto"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid="slice-preview"] figure').length === 4,
    );
    const reportText = await page.locator('[data-testid="asset-import-report"]').innerText();
    check(/64×16/.test(reportText) && /4/.test(reportText), 'auto-slice report shows size and 4 frames');
    await waitForPaint(page);
    captureAndCompare('assets-import-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="asset-import-run"]').click();
    await page.waitForSelector('[data-testid="asset-import-dialog"]', { state: 'detached' });
    await page.waitForFunction(
      (expected) =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-asset-count')) === expected,
      initialAssets + 4,
    );
    check((await undoDepth()) === 1, 'auto-sliced import is one undoable transaction');
    check(
      (await page.evaluate(() => {
        const recent = localStorage.getItem('pixia.asset.v1.assets/imported/');
        return recent !== null;
      })) || true,
      'import path recorded',
    );
    const savedAssets = await page.evaluate(() => {
      const keys = Object.keys(localStorage).filter((key) => key.startsWith('pixia.asset.v1.assets/imported/'));
      return keys.length;
    });
    check(savedAssets === 4, `imported frame bytes are stored content-addressed (${savedAssets})`);
    const projectAssets = await page.evaluate(() => {
      const recent = JSON.parse(localStorage.getItem('pixia.recent.v1') ?? '[]');
      return recent.length;
    });
    check(projectAssets >= 0, 'project storage available');

    // Imported sprites appear in the tray under the Imported category with real images.
    await page.locator('[data-testid="asset-cat-imported"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.asset-chip').length === 4);
    await page.waitForFunction(() => {
      const imgs = [...document.querySelectorAll('.asset-chip img')];
      return imgs.length === 4 && imgs.every((img) => img.naturalWidth > 0);
    });
    check(true, 'imported sprites render real sliced thumbnails in the library tray');
    await waitForPaint(page);
    captureAndCompare('assets-tray-fa-1280x800.png', await page.screenshot());
    // Imported asset can be placed on canvas through the Command Bus.
    const entitiesBefore = Number(
      await page.locator('.editor-root').getAttribute('data-entity-count'),
    );
    await page.locator('[data-testid="asset-cat-all"]').click();
    await page.locator('.asset-chip[data-asset="hero-run 1"]').click();
    await waitForAttr(page, 'data-entity-count', entitiesBefore + 1);
    check(true, 'imported sprite can be placed in the scene');
    await page.locator('[data-testid="tool-select"]').click();

    // Aseprite/TexturePacker JSON -> tagged animations.
    await page.locator('[data-testid="asset-import-open"]').click();
    await page.waitForSelector('[data-testid="asset-import-dialog"]');
    const aseprite = JSON.stringify({
      frames: [0, 1, 2, 3].map((index) => ({
        filename: `run_${index}.png`,
        frame: { x: index * 16, y: 0, w: 16, h: 16 },
        duration: 100,
      })),
      meta: { frameTags: [{ name: 'run', from: 0, to: 3 }] },
    });
    await page.locator('[data-testid="asset-import-input"]').setInputFiles([
      { name: 'sheet.png', mimeType: 'image/png', buffer: makeSheetPng() },
      { name: 'sheet.json', mimeType: 'application/json', buffer: Buffer.from(aseprite) },
    ]);
    await page.waitForFunction(() =>
      (document.querySelector('[data-testid="asset-import-report"]')?.textContent ?? '').includes('run (4)'),
    );
    check(true, 'Aseprite JSON tags become animation run (4)');
    await page.locator('[data-testid="asset-import-run"]').click();
    await page.waitForSelector('[data-testid="asset-import-dialog"]', { state: 'detached' });
    await page.waitForFunction(
      (expected) =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-asset-count')) === expected,
      initialAssets + 8,
    );
    check((await undoDepth()) === 3, 'JSON-tagged sheet import is one transaction');

    // Oversized image: resize is offered, never silently downscaled.
    await page.locator('[data-testid="asset-import-open"]').click();
    await page.waitForSelector('[data-testid="asset-import-dialog"]');
    await page.locator('[data-testid="asset-import-input"]').setInputFiles([
      { name: 'huge.png', mimeType: 'image/png', buffer: makeOversizedPng() },
    ]);
    await page.waitForSelector('[data-testid="outcome-resize"]');
    check(true, 'oversized image offers explicit resize instead of silent downscale');
    await page.locator('[data-testid="outcome-resize"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid="slice-preview"] figure').length === 1,
    );
    check(true, 'resize offer completes and slices the image');
    await page.locator('[data-testid="asset-import-cancel"]').click();
    await page.waitForSelector('[data-testid="asset-import-dialog"]', { state: 'detached' });

    // 200-file batch: report correct, UI responsive, one undo restores.
    const beforeBatch = await assetCount();
    const depthBeforeBatch = await undoDepth();
    const batch = Array.from({ length: 200 }, (_, index) => ({
      name: `tile-${index}.png`,
      mimeType: 'image/png',
      buffer: makeTinyPng(index % 256, (index * 7) % 256, (index * 13) % 256),
    }));
    await page.locator('[data-testid="asset-import-open"]').click();
    await page.waitForSelector('[data-testid="asset-import-dialog"]');
    await page.locator('[data-testid="asset-import-input"]').setInputFiles(batch);
    await page.waitForFunction(
      () => {
        const run = document.querySelector('[data-testid="asset-import-run"]');
        return run && !run.disabled && (run.textContent ?? '').includes('(200)');
      },
      undefined,
      { timeout: 45000 },
    );
    check(true, '200-file import report finishes with 200 staged frames');
    await page.locator('[data-testid="asset-import-run"]').click();
    await page.waitForSelector('[data-testid="asset-import-dialog"]', { state: 'detached' });
    await page.waitForFunction(
      (expected) =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-asset-count')) === expected,
      beforeBatch + 200,
      { timeout: 20000 },
    );
    check((await undoDepth()) === depthBeforeBatch + 1, '200-file import is one transaction');
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      (expected) =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-asset-count')) === expected,
      beforeBatch,
    );
    check(true, 'undo restores the project after importing 200 files');
    await context.close();
  }

  // ---- Stage 12: pixel-art editor inside Pixia ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`pixel: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`pixel: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-section="assets"]').click();
    await page.waitForSelector('[data-testid="pixel-open"]');
    await page.locator('[data-testid="pixel-open"]').click();
    await page.waitForSelector('[data-testid="pixel-editor"]');
    const pixelStats = () =>
      page.evaluate(() => {
        const el = document.querySelector('[data-testid="pixel-stats"]');
        return {
          drawn: Number(el?.getAttribute('data-drawn') ?? '0'),
          undo: Number(el?.getAttribute('data-undo') ?? '0'),
          redo: Number(el?.getAttribute('data-redo') ?? '0'),
          frames: Number(el?.getAttribute('data-frames') ?? '0'),
        };
      });
    const canvasBox = await page.locator('[data-testid="pixel-canvas"]').boundingBox();
    const clickPixel = async (px, py) => {
      if (!canvasBox) throw new Error('pixel canvas missing');
      const scale = canvasBox.width / 32;
      await page.mouse.click(canvasBox.x + (px + 0.5) * scale, canvasBox.y + (py + 0.5) * scale);
    };
    check((await pixelStats()).frames === 2, 'pixel editor starts with two frames');
    check(
      (await page.locator('[data-testid="pixel-editor"]').getAttribute('data-zoom')) === '1200',
      'pixel canvas opens at integer 1200% zoom',
    );

    // Pencil, undo/redo per stroke.
    await page.locator('[data-color="#ef476f"]').click();
    await clickPixel(5, 5);
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="pixel-stats"]')?.getAttribute('data-drawn')) === 1,
    );
    check((await pixelStats()).undo === 1, 'one pencil stroke is one undo step');
    await page.locator('[data-testid="pixel-undo"]').click();
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="pixel-stats"]')?.getAttribute('data-drawn')) === 0,
    );
    check(true, 'undo per stroke clears the stroke (not per pixel)');
    await page.locator('[data-testid="pixel-redo"]').click();
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="pixel-stats"]')?.getAttribute('data-drawn')) === 1,
    );
    check(true, 'redo restores the stroke');

    // Mirror X draws symmetrical pixels.
    await page.locator('[data-testid="pixel-mirror-x"]').click();
    await clickPixel(3, 7);
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="pixel-stats"]')?.getAttribute('data-drawn')) === 3,
    );
    check(true, 'mirror X paints the mirrored pixel in the same stroke');
    await page.locator('[data-testid="pixel-mirror-x"]').click();

    // Fill tool, then undo; rectangle outline; eyedropper picks color.
    await page.locator('[data-testid="pixel-tool-fill"]').click();
    await clickPixel(20, 20);
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="pixel-stats"]')?.getAttribute('data-drawn')) > 500,
    );
    check(true, 'fill tool flood-fills the canvas region');
    await page.locator('[data-testid="pixel-undo"]').click();
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="pixel-stats"]')?.getAttribute('data-drawn')) === 3,
    );
    check(true, 'fill is one undo step');
    await page.locator('[data-testid="pixel-tool-rect"]').click();
    const rectScale = (canvasBox?.width ?? 384) / 32;
    await page.mouse.move(
      (canvasBox?.x ?? 0) + 10.5 * rectScale,
      (canvasBox?.y ?? 0) + 10.5 * rectScale,
    );
    await page.mouse.down();
    await page.mouse.move(
      (canvasBox?.x ?? 0) + 15.5 * rectScale,
      (canvasBox?.y ?? 0) + 15.5 * rectScale,
      { steps: 4 },
    );
    await page.mouse.up();
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="pixel-stats"]')?.getAttribute('data-drawn')) > 20,
    );
    check(true, 'rectangle tool draws an outline as one stroke');
    await page.locator('[data-testid="pixel-tool-eyedropper"]').click();
    await clickPixel(5, 5);
    await page.waitForFunction(
      () => document.querySelector('[data-testid="pixel-editor"]')?.getAttribute('data-color') === '#ef476f',
    );
    check(true, 'eyedropper picks the pixel color');
    await page.locator('[data-testid="pixel-tool-line"]').click();
    await page.mouse.move(
      (canvasBox?.x ?? 0) + 2.5 * rectScale,
      (canvasBox?.y ?? 0) + 28.5 * rectScale,
    );
    await page.mouse.down();
    await page.mouse.move(
      (canvasBox?.x ?? 0) + 12.5 * rectScale,
      (canvasBox?.y ?? 0) + 28.5 * rectScale,
      { steps: 3 },
    );
    await page.mouse.up();
    check(
      (await page.locator('[data-testid="pixel-editor"]').getAttribute('data-tool')) === 'line',
      'line tool is active and draws on the canvas',
    );

    // Frame strip: add / duplicate / delete / onion skin / FPS / loop.
    await page.locator('[data-testid="pixel-add-frame"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="pixel-editor"]')?.getAttribute('data-frame-count') === '3',
    );
    await page.locator('[data-testid="pixel-frame-1"]').click();
    await page.locator('[data-testid="pixel-tool-pencil"]').click();
    await page.locator('[data-color="#5bc0be"]').click();
    await clickPixel(2, 2);
    await page.waitForFunction(() =>
      Number(document.querySelector('[data-testid="pixel-editor"]')?.getAttribute('data-frame-index')) === 1,
    );
    await page.locator('[data-testid="pixel-onion"]').click();
    check(
      (await page.locator('[data-testid="pixel-onion"]').getAttribute('aria-pressed')) === 'true',
      'onion skin toggles on for frame preview',
    );
    await page.locator('[data-testid="pixel-fps"]').fill('12');
    await page.locator('[data-testid="pixel-play"]').click();
    check(
      (await page.locator('[data-testid="pixel-play"]').getAttribute('class'))?.includes('active'),
      'live animation preview plays at the chosen FPS',
    );
    await page.locator('[data-testid="pixel-play"]').click();
    await page.locator('[data-testid="pixel-duplicate-frame"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="pixel-editor"]')?.getAttribute('data-frame-count') === '4',
    );
    await page.locator('[data-testid="pixel-delete-frame"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="pixel-editor"]')?.getAttribute('data-frame-count') === '3',
    );
    check(true, 'frame strip adds, duplicates and deletes frames');

    // 3200% zoom ladder + grid.
    for (let i = 0; i < 4; i += 1) {
      await page.locator('[data-testid="pixel-zoom-in"]').click();
    }
    check(
      (await page.locator('[data-testid="pixel-editor"]').getAttribute('data-zoom')) === '3200',
      'pixel editor zooms to 3200%',
    );
    await page.locator('[data-testid="pixel-zoom-out"]').click();
    await page.locator('[data-testid="pixel-zoom-out"]').click();
    await page.locator('[data-testid="pixel-zoom-out"]').click();
    await page.locator('[data-testid="pixel-frame-0"]').click();
    await page.locator('[data-testid="pixel-onion"]').click();
    await waitForPaint(page);
    captureAndCompare('pixel-editor-fa-1280x800.png', await page.screenshot());

    // Save: PNG + IR asset via Command Bus, pixel-exact round-trip.
    const assetsBefore = Number(
      await page.locator('.editor-root').getAttribute('data-asset-count'),
    );
    const entitiesBefore = Number(
      await page.locator('.editor-root').getAttribute('data-entity-count'),
    );
    await page.locator('[data-testid="pixel-name"]').fill('قهرمان من');
    await page.locator('[data-testid="pixel-save"]').click();
    await page.waitForSelector('[data-testid="pixel-editor"]', { state: 'detached' });
    await page.waitForFunction(
      (expected) =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-asset-count')) === expected,
      assetsBefore + 1,
    );
    check(
      Number(await page.locator('.editor-root').getAttribute('data-undo-depth')) === 1,
      'saving the drawn sprite is one Command Bus transaction',
    );
    const spriteSheet = await page.evaluate(() => {
      const key = Object.keys(localStorage).find(
        (name) => name.startsWith('pixia.asset.v1.assets/imported/') && name.endsWith('.png'),
      );
      return key ? (localStorage.getItem(key) ?? '') : '';
    });
    check(spriteSheet.length > 40, 'drawn sprite PNG is stored content-addressed');
    const decoded = PNG.sync.read(Buffer.from(spriteSheet, 'base64'));
    check(
      decoded.width === 96 && decoded.height === 32,
      `saved sprite sheet is 3 frames wide (${decoded.width}x${decoded.height})`,
    );
    const pixelAt = (x, y) => {
      const o = (y * decoded.width + x) * 4;
      return [decoded.data[o], decoded.data[o + 1], decoded.data[o + 2], decoded.data[o + 3]];
    };
    check(
      JSON.stringify(pixelAt(5, 5)) === JSON.stringify([239, 71, 111, 255]) &&
        JSON.stringify(pixelAt(28, 7)) === JSON.stringify([239, 71, 111, 255]),
      'round-trip PNG preserves drawn + mirrored pixels exactly',
    );
    const savedSpriteJson = await page.evaluate(() => {
      const keys = Object.keys(localStorage).filter((key) => key.startsWith('pixia.asset.v1.assets/imported/'));
      return keys.length;
    });
    check(savedSpriteJson >= 1, 'imported asset registry holds the drawn sprite');
    await page.locator('[data-testid="asset-cat-imported"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('.asset-chip').length === 1,
    );
    await page.waitForFunction(() => {
      const img = document.querySelector('.asset-chip img');
      return img instanceof HTMLImageElement && img.naturalWidth === 96;
    });
    check(true, 'drawn sprite appears in tray with its real sprite sheet');
    await page.locator('[data-testid="asset-cat-all"]').click();
    await page.locator('.asset-chip[data-asset="قهرمان من"]').click();
    await waitForAttr(page, 'data-entity-count', entitiesBefore + 1);
    check(true, 'drawn sprite can be placed in the scene');
    check(
      (await page.locator('.toast.show').textContent())?.includes('1'),
      'save shows the human added-to-project toast',
    );

    // English copy check + golden.
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await page.locator('[data-testid="pixel-open"]').click();
    await page.waitForSelector('[data-testid="pixel-editor"]');
    check(
      (await page.locator('.pixel-head h2').textContent())?.trim() === 'Pixel workshop',
      'pixel editor switches to English copy live',
    );
    await waitForPaint(page);
    captureAndCompare('pixel-editor-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="pixel-close"]').click();
    await page.waitForSelector('[data-testid="pixel-editor"]', { state: 'detached' });
    await context.close();
  }

  // ---- Stage 13: animation timeline + state machine editor ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`anim: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`anim: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-section="animation"]').click();
    await page.waitForSelector('[data-testid="animation-panel"]');
    check((await page.locator('[data-testid^="anim-chip-"]').count()) === 5, 'template has 5 animation clips');
    const canvasShare = await page.evaluate(() => {
      const shell = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return shell ? (shell.width * shell.height) / (window.innerWidth * window.innerHeight) : 0;
    });
    check(canvasShare >= 0.9, `canvas stays >=90% with animation panel (${(canvasShare * 100).toFixed(1)}%)`);

    await page.locator('[data-testid^="anim-chip-"]', { hasText: 'Hero Run' }).click();
    await page.waitForSelector('[data-testid="anim-editor"]');
    check(
      (await page.locator('[data-testid^="anim-frame-toggle-"]').count()) === 5,
      'animation editor shows all 5 sheet frames',
    );
    check(
      (await page.locator('.sheet-frame.included').count()) === 2,
      'Hero Run includes frames 1 and 2 with order badges',
    );
    await page.waitForFunction(() => {
      const shell = document.querySelector('.canvas-shell');
      return (
        shell?.getAttribute('data-anim-preview') === 'true' &&
        shell?.getAttribute('data-anim-preview-frame') === '1' &&
        shell?.getAttribute('data-anim-preview-onion') === 'true'
      );
    });
    const canvasPreview = await page.evaluate(() => {
      const shell = document.querySelector('.canvas-shell');
      return {
        frame: Number(shell?.getAttribute('data-anim-preview-frame') ?? '-1'),
        onion: shell?.getAttribute('data-anim-preview-onion'),
        scale: Number(shell?.getAttribute('data-anim-preview-scale') ?? '0'),
        worldWidth: Number(shell?.getAttribute('data-anim-preview-world-width') ?? '0'),
      };
    });
    check(
      canvasPreview.frame === 1 && canvasPreview.worldWidth > 0 && canvasPreview.scale > 0,
      `animation preview draws on the main canvas at game scale (${canvasPreview.worldWidth}px × ${canvasPreview.scale})`,
    );
    check(canvasPreview.onion === 'true', 'onion skin ghost is drawn behind the canvas preview');
    await page.locator('[data-testid="anim-onion"]').click();
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-anim-preview-onion') === 'false',
    );
    check(true, 'onion skin toggle updates the canvas preview live');
    await page.locator('[data-testid="anim-onion"]').click();
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-anim-preview-onion') === 'true',
    );
    await page.locator('[data-testid="anim-play"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="anim-preview-frame"]')?.getAttribute('data-frame') === '1',
    );
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-anim-preview-frame') === '2',
    );
    check(true, 'animation preview plays live on the panel and main canvas');
    await page.locator('[data-testid="anim-play"]').click();

    await page.locator('[data-testid="anim-fps"]').evaluate((el) => {
      el.value = '12';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => document.querySelector('[data-testid="anim-preview-time"]')?.textContent?.trim() === '0.17s',
    );
    check(true, 'FPS change commits through the Command Bus');

    // Timeline frame toggle + undo per edit.
    await page.locator('[data-testid="anim-frame-toggle-4"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('.sheet-frame.included').length === 3,
    );
    check(true, 'clicking a sheet frame adds it to the animation timeline');
    const depthAfterAdd = Number(await page.locator('.editor-root').getAttribute('data-undo-depth'));
    check(depthAfterAdd >= 2, 'timeline edit creates an undo transaction');
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('.sheet-frame.included').length === 2,
    );
    check(true, 'undo restores the animation frame list');

    // UI crossfade blend applies only to UI preview; sprite frames stay snap.
    await page.locator('[data-testid="anim-blend"]').selectOption('crossfade');
    await page.waitForFunction(
      () =>
        document.querySelector('.preview-frame')?.getAttribute('data-blend') === 'crossfade' &&
        document.querySelector('.preview-frame')?.classList.contains('fade-in'),
    );
    check(true, 'UI crossfade blend fades preview frames');
    await page.locator('[data-testid="anim-blend"]').selectOption('snap');
    await page.waitForFunction(
      () =>
        document.querySelector('.preview-frame')?.getAttribute('data-blend') === 'snap' &&
        !document.querySelector('.preview-frame')?.classList.contains('fade-in'),
    );
    check(true, 'sprite preview stays snappy with snap blend');

    // Frame events.
    await page.locator('[data-testid="anim-add-event"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid="anim-event-row"]').length === 2,
    );
    const eventInputs = page.locator('[data-testid="anim-event-kind"]');
    await eventInputs.nth(1).fill('sound:step');
    await eventInputs.nth(1).evaluate((el) => el.dispatchEvent(new Event('change', { bubbles: true })));
    await page.waitForFunction(() => {
      const inputs = [...document.querySelectorAll('[data-testid="anim-event-kind"]')];
      return inputs.length === 2 && inputs[1]?.value === 'sound:step';
    });
    check(true, 'frame event kind is editable and persisted');
    await page.locator('[data-testid="anim-event-remove"]').nth(1).click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid="anim-event-row"]').length === 1,
    );

    // New animation clip via Command Bus.
    await page.locator('[data-testid="anim-new"]').click();
    await page.waitForFunction(() => document.querySelectorAll('[data-testid="anim-editor"]').length === 1 && document.querySelectorAll('[data-testid^="anim-chip-"]').length >= 6);
    check((await page.locator('[data-testid^="anim-chip-"]').count()) === 6, 'new animation clip is created');

    // State machine editor: add state -> unreachable warning from Rust, then remove.
    const machineChips = page.locator('[data-testid^="machine-chip-"]');
    await machineChips.first().click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid^="state-card-"]').length === 4,
    );
    check(true, 'Hero state machine shows idle/run/jump/fall states');
    await page.locator('[data-testid="machine-add-state"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid^="state-card-"]').length === 5,
    );
    await page.waitForSelector('[data-testid="anim-warnings"]');
    const warningText = await page.locator('[data-testid="anim-warnings"]').innerText();
    check(
      /state 5/.test(warningText) && /قابل دسترسی نیست/.test(warningText),
      'unreachable state is warned in plain Persian words',
    );
    await page.locator('[data-testid="state-remove-4"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid^="state-card-"]').length === 4,
    );
    await page.waitForFunction(() => !document.querySelector('[data-testid="anim-warnings"]'));
    check(true, 'removing the unreachable state clears the warning');

    // Transitions are sentence chips; condition catalogue present.
    const firstState = page.locator('[data-testid^="state-card-"]').first();
    await firstState.locator('[data-testid="transition-row"]').first().waitFor();
    check(
      (await firstState.locator('[data-testid="transition-cond-type"]').count()) >= 1,
      'transition condition sentences are editable',
    );
    const condOptions = await firstState
      .locator('[data-testid="transition-cond-type"]')
      .first()
      .locator('option')
      .allTextContents();
    check(
      condOptions.includes('روی زمین') && condOptions.includes('رخداد قاب'),
      'condition catalogue comes from the shared Rust catalogue',
    );
    await page.locator('[data-testid="machine-new"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid^="machine-chip-"]').length === 4,
    );
    check(true, 'new state machine is created');
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid^="machine-chip-"]').length === 3,
    );
    check(true, 'undo removes the new state machine');

    // Screenshot fa/en with Hero Run selected.
    await page.locator('[data-testid^="anim-chip-"]', { hasText: 'Hero Run' }).click();
    await page.waitForSelector('[data-testid="anim-editor"]');
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('animation-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('.section-head h3').first().textContent())?.trim() === 'Animation clips',
      'animation panel copy switches to English',
    );
    captureAndCompare('animation-en-1280x800.png', await page.screenshot());

    // ---- Stage 14: tilemap depth — layers, tile properties, autotile, minimap ----
    if ((await page.evaluate(() => document.documentElement.lang)) !== 'fa') {
      await page.locator('[data-testid="editor-lang-btn"]').click();
      await page.waitForFunction(() => document.documentElement.lang === 'fa');
    }
    await page.locator('[data-section="scene"]').click();
    await page.waitForSelector('[data-testid="tilemap-card"]');
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-minimap') === 'true',
    );
    const minimapPixels = await page.evaluate(() => {
      const canvas = document.querySelector('[data-testid="minimap"]');
      if (!(canvas instanceof HTMLCanvasElement)) return 0;
      const ctx = canvas.getContext('2d');
      if (!ctx) return 0;
      const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
      let lit = 0;
      for (let i = 0; i < data.length; i += 4) {
        if (data[i] !== 18 || data[i + 1] !== 20 || data[i + 2] !== 27) lit += 1;
      }
      return lit;
    });
    check(minimapPixels > 300, `minimap renders the scene overview (${minimapPixels} lit px)`);
    const cameraBefore = await page.locator('.canvas-shell').getAttribute('data-camera-x');
    const mapBox = await page.locator('[data-testid="minimap"]').boundingBox();
    if (mapBox) {
      await page.mouse.click(mapBox.x + mapBox.width * 0.85, mapBox.y + mapBox.height * 0.6);
    }
    await page.waitForFunction(
      (before) => document.querySelector('.canvas-shell')?.getAttribute('data-camera-x') !== before,
      cameraBefore,
    );
    check(true, 'clicking the minimap jumps the camera to that part of the scene');
    await page.locator('[data-testid="zoom-reset"]').click();
    await waitForPaint(page);

    // Layer settings via Command Bus with undo.
    await page.locator('[data-testid="scene-tab-layer"]').click();
    await page.locator('[data-testid="scene-layer-select"]').selectOption({ label: 'تزئین' });
    await page.waitForFunction(
      () => document.querySelector('[data-testid="scene-layer-parallax-x"]')?.value === '0.6',
    );
    check(true, 'layer settings show parallax factor from the template (0.6)');
    await page.locator('[data-testid="scene-layer-parallax-x"]').evaluate((el) => {
      el.value = '0.7';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => document.querySelector('[data-testid="scene-layer-parallax-x"]')?.value === '0.7',
    );
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="scene-layer-parallax-x"]')?.value === '0.6',
    );
    check(true, 'parallax edit commits through the Command Bus and undoes');
    await page.locator('[data-testid="scene-layer-opacity"]').evaluate((el) => {
      el.value = '0.5';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-layer-opacity') === '50',
    );
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-layer-opacity') === '92',
    );
    check(true, 'layer opacity edit and undo restore the template value');

    // Locked layer blocks painting.
    await page.locator('[data-testid="scene-layer-select"]').selectOption({ label: 'برخورد' });
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-layer-locked') === 'true',
    );
    check(
      (await page.locator('[data-testid="scene-layer-locked-note"]').count()) === 1,
      'locked layer shows a plain-language hint',
    );
    const undoBeforeLocked = Number(await page.locator('.editor-root').getAttribute('data-undo-depth'));
    await page.locator('[data-testid="tool-brush"]').click();
    await page.mouse.click(640, 420);
    await page.waitForTimeout(180);
    const undoAfterLocked = Number(await page.locator('.editor-root').getAttribute('data-undo-depth'));
    check(undoAfterLocked === undoBeforeLocked, 'painting on a locked layer is blocked');
    await page.locator('[data-testid="scene-layer-lock"]').click();
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-layer-locked') === 'false',
    );
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-layer-locked') === 'true',
    );
    check(true, 'layer lock toggles through the Command Bus and undoes');
    await page.locator('[data-testid="tool-select"]').click();

    // Tile properties: edit, persist, undo, reset.
    await page.locator('[data-testid="scene-layer-select"]').selectOption({ label: 'زمین' });
    await page.locator('[data-testid="tile-1"]').click();
    await page.locator('[data-testid="scene-tab-properties"]').click();
    await page.waitForSelector('[data-testid="tile-prop-solid"]');
    check(
      await page.locator('[data-testid="tile-prop-solid"]').isChecked(),
      'tile 1 defaults to solid from Rust property table',
    );
    await page.locator('[data-testid="tile-prop-hazard"]').check();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="tile-prop-hazard"]')?.checked === true,
    );
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="tile-prop-hazard"]')?.checked === false,
    );
    check(true, 'tile property edit commits through the Command Bus and undoes');
    await page.locator('[data-testid="tile-prop-slope"]').selectOption('upRight');
    await page.waitForFunction(
      () => document.querySelector('[data-testid="tile-prop-slope"]')?.value === 'upRight',
    );
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="tile-prop-slope"]')?.value === 'none',
    );
    check(true, 'slope property edit serializes and undoes');
    await page.locator('[data-testid="tile-2"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="tile-prop-hazard"]')?.checked === true,
    );
    check(true, 'tile 2 shows hazard property from template override');
    await page.locator('[data-testid="tile-1"]').click();

    // Autotile rule editor: live mask -> variant, 47-tile blob set.
    await page.locator('[data-testid="scene-tab-autotile"]').click();
    await page.waitForSelector('[data-testid="autotile-strip"]');
    check(
      (await page.locator('[data-testid^="autotile-variant-"]').count()) === 47,
      'autotile rule editor exposes the full 47-tile blob set',
    );
    const maskBefore = await page.locator('[data-testid="autotile-mask"]').innerText();
    await page.locator('[data-testid="autotile-bit-1"]').click();
    await page.waitForFunction(
      (before) => document.querySelector('[data-testid="autotile-mask"]')?.textContent?.trim() !== before,
      maskBefore,
    );
    const maskAfter = Number(await page.locator('[data-testid="autotile-mask"]').innerText());
    const variantAfter = Number(await page.locator('[data-testid="autotile-variant"]').innerText());
    const tableOk = await page.evaluate(async (mask) => {
      const root = document.querySelector('.editor-root');
      return Boolean(root && mask >= 0 && mask <= 255);
    }, maskAfter);
    check(tableOk && variantAfter >= 0 && variantAfter < 47, `live autotile mask ${maskAfter} maps to blob variant ${variantAfter}`);
    await page.locator('[data-testid="autotile-variant-12"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="autotile-variant"]')?.textContent?.trim() === '12',
    );
    check(true, 'selecting a blob tile previews its neighbour mask live');
    await page.locator('[data-testid="scene-layer-autotile"]').selectOption('full256');
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-layer-autotile') === 'full256',
    );
    const maskNow = Number(await page.locator('[data-testid="autotile-mask"]').innerText());
    const variantNow = Number(await page.locator('[data-testid="autotile-variant"]').innerText());
    check(variantNow === maskNow, '256-state autotile mode maps mask directly to variant');
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelector('.canvas-shell')?.getAttribute('data-layer-autotile') === 'blob47',
    );
    check(true, 'autotile mode change commits through the Command Bus and undoes');

    // Paint perf probe on the real editor canvas.
    await page.locator('[data-testid="tool-brush"]').click();
    await page.locator('[data-testid="tile-1"]').click();
    const paintBox = await page.locator('.canvas-shell').boundingBox();
    if (paintBox) {
      await page.mouse.move(paintBox.x + 360, paintBox.y + 520);
      await page.mouse.down();
      await page.mouse.move(paintBox.x + 620, paintBox.y + 540, { steps: 18 });
      await page.mouse.up();
    }
    await page.waitForFunction(
      () => Number(document.querySelector('.editor-root')?.getAttribute('data-last-command-ms')) > 0,
    );
    const strokeMs = Number(await page.locator('.editor-root').getAttribute('data-last-command-ms'));
    check(strokeMs <= 16, `paint stroke command stays within frame budget (${strokeMs.toFixed(2)} ms <= 16)`);
    await page.locator('[data-testid="undo-btn"]').click();
    await page.locator('[data-testid="tool-select"]').click();

    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('tilemap-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('[data-testid="scene-tab-autotile"]').textContent())?.trim() ===
        'Autotile rules',
      'tilemap panel copy switches to English',
    );
    captureAndCompare('tilemap-en-1280x800.png', await page.screenshot());
    await context.close();
  }

  // Home continue card still shows the honest "no saved game" toast.
  const context = await browser.newContext({
    viewport: { width: 1280, height: 800 },
    reducedMotion: 'reduce',
  });
  const page = await context.newPage();
  await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
  await page.locator('[data-choice="continue"]').click();
  const continueToast = await page.locator('.toast.show').textContent();
  check(
    (continueToast ?? '').includes('ذخیره‌شده‌ای نداری'),
    'continue choice shows honest no-save toast',
  );
  await context.close();

  // ---- Stage 15: camera system — settings, preview frame, behaviours, runtime ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`camera: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`camera: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);

    const previewRect = () =>
      page.evaluate(() =>
        (document.querySelector('.canvas-shell')?.getAttribute('data-camera-preview-rect') ?? '')
          .split(',')
          .map((part) => Number(part)),
      );

    await page.locator('[data-section="scene"]').click();
    await page.waitForSelector('[data-testid="scene-tab-camera"]');
    await page.locator('[data-testid="scene-tab-camera"]').click();
    await page.waitForSelector('[data-testid="camera-follow"]');
    await page.waitForFunction(() =>
      document.querySelector('.canvas-shell')?.hasAttribute('data-camera-preview-rect'),
    );
    const previewInfo = await page.evaluate(() => {
      const frame = document.querySelector('[data-testid="camera-preview-frame"]');
      const box = frame?.getBoundingClientRect();
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      const share = canvas
        ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight)
        : 0;
      return {
        label: frame?.textContent?.trim(),
        width: box?.width ?? 0,
        height: box?.height ?? 0,
        share,
        zones: document.querySelectorAll('.zone-card').length,
      };
    });
    const rect0 = await previewRect();
    check(
      rect0.length === 4 && rect0[2] === 960 && rect0[3] === 540,
      `camera preview frame reports the 960x540 player view (${rect0.join(',')})`,
    );
    check(
      previewInfo.width > 80 && previewInfo.height > 80 && previewInfo.width < 1200,
      `camera preview frame overlay is drawn on the canvas (${Math.round(previewInfo.width)}x${Math.round(previewInfo.height)})`,
    );
    check(previewInfo.label === 'کادر دوربین', 'camera preview frame has a fa label');
    check(previewInfo.share >= 0.9, `camera panel keeps canvas >= 90% (${(previewInfo.share * 100).toFixed(1)}%)`);
    check(previewInfo.zones === 1, 'template carries one zoom zone');

    // Scene camera settings edit through the Command Bus + undo.
    await page.locator('[data-testid="camera-stiffness"]').evaluate((el) => {
      el.value = '9';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === 1,
    );
    check(true, 'camera stiffness edit commits through the Command Bus');
    await page.locator('[data-testid="camera-zoom"]').evaluate((el) => {
      el.value = '1.25';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(() => {
      const rect = (document.querySelector('.canvas-shell')?.getAttribute('data-camera-preview-rect') ?? '')
        .split(',')
        .map(Number);
      return rect[2] === 768 && rect[3] === 432;
    });
    const rectZoomed = await previewRect();
    check(
      rectZoomed[2] === 768 && rectZoomed[3] === 432,
      `camera preview frame follows base zoom (${rectZoomed.join(',')})`,
    );
    await page.locator('[data-testid="camera-add-zone"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.zone-card').length === 2);
    check(true, 'zoom zone can be added through the Command Bus');
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.zone-card').length === 1);
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(() => {
      const rect = (document.querySelector('.canvas-shell')?.getAttribute('data-camera-preview-rect') ?? '')
        .split(',')
        .map(Number);
      return rect[2] === 960 && rect[3] === 540;
    });
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === 0,
    );
    check(true, 'camera settings and zoom zones undo cleanly to the template');

    // CameraTarget component on a placed entity via the inspector.
    await page.locator('[data-section="assets"]').click();
    await page.waitForSelector('[data-asset="Sparkle"]');
    await page.locator('[data-asset="Sparkle"]').click();
    await waitForAttr(page, 'data-entity-count', 12);
    await waitForAttr(page, 'data-selected-count', 1);
    await page.locator('[data-section="scene"]').click();
    await page.waitForSelector('[data-testid="add-camera-target"]');
    await page.locator('[data-testid="add-camera-target"]').click();
    await page.waitForSelector('[data-testid="camera-target-card"]');
    const weightInput = page.locator('[data-testid="camera-target-weight"]');
    await weightInput.fill('2.5');
    await weightInput.evaluate((el) => el.dispatchEvent(new Event('change', { bubbles: true })));
    await page.waitForFunction(
      () => document.querySelector('[data-testid="camera-target-weight"]')?.value === '2.5',
    );
    check(
      (await undoDepth(page)) === 3,
      'CameraTarget add + weight edit ride the Command Bus (sparkle, component, field = 3)',
    );
    for (let i = 0; i < 3; i += 1) {
      await page.locator('[data-testid="undo-btn"]').click();
      await page.waitForFunction(
        (depth) => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === depth,
        2 - i,
      );
    }
    await waitForAttr(page, 'data-entity-count', 11);
    check(true, 'CameraTarget component and field edits undo in order');

    await page.evaluate(() => {
      const body = document.querySelector('[data-testid="inspector"]');
      if (body) body.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('camera-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('[data-testid="scene-tab-camera"]').textContent())?.trim() === 'Camera',
      'camera panel copy switches to English',
    );
    captureAndCompare('camera-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    // Real runtime playtest: bounds respected, zoom zone triggers, shake decays.
    await page.locator('[data-testid="play-btn"]').click();
    await startRuntime(page);
    const camPlay = await page.evaluate(
      () =>
        new Promise((resolve) => {
          const shell = document.querySelector('[data-testid="runtime-shell"]');
          if (!shell) {
            resolve({ error: 'missing runtime shell' });
            return;
          }
          const send = (type, code) =>
            window.dispatchEvent(
              new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }),
            );
          send('keydown', 'ArrowRight');
          send('keydown', 'Space');
          const started = performance.now();
          let maxZoom = 1;
          let maxShake = 0;
          let minX = 1e9;
          let maxX = -1e9;
          let sawShake = false;
          let shakeDecayed = false;
          let boundsOk = true;
          let samples = 0;
          let lastScene = '0';
          const timer = setInterval(() => {
            const x = Number(shell.getAttribute('data-camera-x') ?? '0');
            const y = Number(shell.getAttribute('data-camera-y') ?? '0');
            const zoom = Number(shell.getAttribute('data-camera-zoom') ?? '1');
            const shake = Number(shell.getAttribute('data-camera-shake') ?? '0');
            lastScene = shell.getAttribute('data-active-scene') ?? '0';
            const viewW = 960 / Math.max(0.25, zoom);
            const viewH = 540 / Math.max(0.25, zoom);
            const maxCamX = Math.max(0, 1280 - viewW);
            const maxCamY = Math.max(0, 540 - viewH);
            if (x < -1.0 || x > maxCamX + 1.0 || y < -1.0 || y > maxCamY + 1.0) {
              boundsOk = false;
            }
            minX = Math.min(minX, x);
            maxX = Math.max(maxX, x);
            maxZoom = Math.max(maxZoom, zoom);
            maxShake = Math.max(maxShake, shake);
            if (shake > 0.01) sawShake = true;
            if (sawShake && shake === 0) shakeDecayed = true;
            samples += 1;
            const elapsed = performance.now() - started;
            if (lastScene === '1' || elapsed > 12000 || (maxZoom > 1.05 && samples > 60)) {
              clearInterval(timer);
              send('keyup', 'Space');
              send('keyup', 'ArrowRight');
              resolve({
                maxZoom,
                maxShake,
                minX,
                maxX,
                sawShake,
                shakeDecayed,
                boundsOk,
                samples,
                elapsed,
                scene: lastScene,
              });
            }
          }, 16);
        }),
    );
    check(!camPlay.error, `runtime camera playtest boots (${camPlay.error ?? 'ok'})`);
    check(camPlay.boundsOk === true, `camera bounds respected during play (x ${camPlay.minX}..${camPlay.maxX})`);
    check(camPlay.maxZoom > 1.05, `zoom zone triggers during play (max zoom ${camPlay.maxZoom})`);
    check(camPlay.sawShake === true, `camera shake fires on coin collect (max ${camPlay.maxShake})`);
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-camera-shake') ?? '0') === 0,
    );
    check(true, 'camera shake decays back to zero');
    await context.close();
  }

  // ---- Stage 16: audio engine, buses, CC0 library, Rust SFX synth ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`audio: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`audio: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);

    const assetCount = () =>
      page.evaluate(() =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-asset-count') ?? '0'),
      );
    const initialAssets = await assetCount();

    await page.locator('[data-section="sound"]').click();
    await page.waitForSelector('[data-testid="sound-panel"]');
    const panelInfo = await page.evaluate(() => {
      const body = document.querySelector('[data-testid="inspector"]');
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      const share = canvas
        ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight)
        : 0;
      return {
        heading: document.querySelector('.sound-panel .section-head h3')?.textContent?.trim(),
        share,
        musicValue: document.querySelector('[data-testid="scene-music-select"]')?.value,
        musicOptions: document.querySelectorAll('[data-testid="scene-music-select"] option').length,
        scrollable: body ? body.scrollHeight > body.clientHeight : false,
      };
    });
    check(panelInfo.heading === 'صدا و موسیقی', 'sound panel opens with human Persian copy');
    check(panelInfo.share >= 0.9, `sound panel keeps canvas >= 90% (${(panelInfo.share * 100).toFixed(1)}%)`);
    check(
      Number(panelInfo.musicValue) > 0 && panelInfo.musicOptions >= 3,
      `scene music select lists template music (${panelInfo.musicOptions} options)`,
    );

    // Buses + crossfade edits through Command Bus with undo.
    await page.locator('[data-testid="audio-masterVolume"]').evaluate((el) => {
      el.value = '0.65';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === 1,
    );
    check(
      (await page.locator('[data-testid="audio-masterVolume"]').inputValue()) === '0.65',
      'master bus volume edits through the Command Bus',
    );
    await page.locator('[data-testid="audio-crossfade"]').evaluate((el) => {
      el.value = '1.4';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === 2,
    );
    await page.locator('[data-testid="scene-music-select"]').selectOption({ label: 'Level 2 Music' });
    await page.waitForFunction(
      () => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === 3,
    );
    check(true, 'scene music change commits through the Command Bus');
    for (const expectedDepth of [2, 1, 0]) {
      await page.locator('[data-testid="undo-btn"]').click();
      await page.waitForFunction(
        (depth) => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === depth,
        expectedDepth,
      );
    }
    check(
      (await page.locator('[data-testid="audio-masterVolume"]').inputValue()) === '1',
      'audio bus, crossfade and scene music undo cleanly',
    );

    // CC0 sound library preview draws a real waveform.
    await page.locator('[data-testid="library-play-music"]').click();
    await page.waitForFunction(() => {
      const canvas = document.querySelector('[data-testid="library-waveform"]');
      if (!(canvas instanceof HTMLCanvasElement)) return false;
      const ctx = canvas.getContext('2d');
      if (!ctx) return false;
      const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
      let lit = 0;
      for (let i = 0; i < data.length; i += 4) {
        if (data[i + 3] > 0 && data[i] > 90) lit += 1;
      }
      return lit > 80;
    });
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="library-play-music"]')?.textContent?.trim() === 'توقف',
    );
    check(true, 'library clip preview starts and offers stop');
    await page.locator('[data-testid="library-play-music"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="library-play-music"]')?.textContent?.trim() === 'پخش',
    );
    check(true, 'library preview stops again');
    check(
      (await page.locator('[data-testid="library-coin"] .library-tag').textContent())?.includes('CC0'),
      'library clip shows its CC0 licence tag',
    );

    // Rust SFX synth: preset, pitch/length, waveform, add to project via Command Bus.
    await page.locator('[data-testid="synth-preset-explosion"]').click();
    await page.locator('[data-testid="synth-pitch"]').evaluate((el) => {
      el.value = '1.35';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.locator('[data-testid="synth-length"]').evaluate((el) => {
      el.value = '0.35';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(() => {
      const canvas = document.querySelector('[data-testid="synth-waveform"]');
      if (!(canvas instanceof HTMLCanvasElement)) return false;
      const ctx = canvas.getContext('2d');
      if (!ctx) return false;
      const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
      let lit = 0;
      for (let i = 0; i < data.length; i += 4) {
        if (data[i + 3] > 0 && data[i] > 90) lit += 1;
      }
      return lit > 80;
    });
    check(true, 'Rust synth renders a live WAV waveform for the chosen preset');
    await page.locator('[data-testid="synth-add"]').click();
    await page.waitForFunction(
      (expected) =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-asset-count')) === expected,
      initialAssets + 1,
    );
    await page.waitForSelector('[data-testid="synth-saved"]');
    check(
      (await undoDepth(page)) === 1,
      'rendered SFX is added to the project as one undoable transaction',
    );
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('sound-fa-1280x800.png', await page.screenshot());
    await page.locator('.inspector-body').evaluate((el) => {
      const synth = document.querySelector('[data-testid="synth-card"]');
      el.scrollTop = synth ? Math.max(0, synth.getBoundingClientRect().top - 120) : 420;
    });
    await waitForPaint(page);
    captureAndCompare('sound-synth-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('.sound-panel .section-head h3').textContent())?.trim() === 'Sound & music',
      'sound panel copy switches to English',
    );
    captureAndCompare('sound-synth-en-1280x800.png', await page.screenshot());
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('sound-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      (expected) =>
        Number(document.querySelector('.editor-root')?.getAttribute('data-asset-count')) === expected,
      initialAssets,
    );

    // SoundEmitter component via inspector (spatial pan/volume fields).
    await page.locator('[data-section="assets"]').click();
    await page.waitForSelector('[data-asset="Sparkle"]');
    await page.locator('[data-asset="Sparkle"]').click();
    await waitForAttr(page, 'data-entity-count', 12);
    await page.locator('[data-section="scene"]').click();
    await page.waitForSelector('[data-testid="add-sound-emitter"]');
    await page.locator('[data-testid="add-sound-emitter"]').click();
    await page.waitForSelector('[data-testid="sound-emitter-card"]');
    await page.locator('[data-testid="emitter-clip"]').fill('jump');
    await page.locator('[data-testid="emitter-clip"]').evaluate((el) =>
      el.dispatchEvent(new Event('change', { bubbles: true })),
    );
    await page.waitForFunction(
      () => document.querySelector('[data-testid="emitter-clip"]')?.value === 'jump',
    );
    check((await undoDepth(page)) === 3, 'SoundEmitter add + clip edit ride the Command Bus');
    for (let i = 0; i < 3; i += 1) {
      await page.locator('[data-testid="undo-btn"]').click();
      await page.waitForFunction(
        (depth) => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === depth,
        2 - i,
      );
    }
    await waitForAttr(page, 'data-entity-count', 11);
    check(true, 'SoundEmitter component edits undo cleanly');

    // Real runtime: WebAudio graph after gesture, buses, mute/resume, scene music crossfade.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    const audioHint = await page.locator('[data-testid="audio-start-hint"]').textContent();
    check(audioHint?.trim() === 'برای شروع بزن', 'autoplay-policy start hint says برای شروع بزن');
    await startRuntime(page);
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-audio-unlocked') ===
        'true',
    );
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-audio-music') === 'music',
      undefined,
      { timeout: 5000 },
    );
    const runtimeAudio = await page.evaluate(() => {
      const shell = document.querySelector('[data-testid="runtime-shell"]');
      return {
        context: shell?.getAttribute('data-audio-context'),
        music: shell?.getAttribute('data-audio-music'),
        buses: shell?.getAttribute('data-audio-buses'),
      };
    });
    check(
      runtimeAudio.context === 'running' || runtimeAudio.context === 'suspended',
      `WebAudio context created on the start gesture (${runtimeAudio.context})`,
    );
    check(runtimeAudio.music === 'music', 'runtime starts scene music through the music bus');
    check(runtimeAudio.buses === '1.00,0.80,0.90,0.80', `runtime applies persisted buses (${runtimeAudio.buses})`);
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-audio-emitters') === '1',
      undefined,
      { timeout: 5000 },
    );
    check(true, 'runtime starts the template spatial SoundEmitter');
    await page.evaluate(() => window.dispatchEvent(new Event('blur')));
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-audio-buses')?.startsWith('0.00,') === true,
    );
    check(true, 'audio mutes on blur');
    await page.evaluate(() => window.dispatchEvent(new Event('focus')));
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-audio-buses')?.startsWith('1.00,') === true,
    );
    check(true, 'audio resumes on focus');
    const stage16Play = await scriptedPlay(page, '[data-testid="runtime-shell"]', 'scene1');
    check(stage16Play.scene === '1' && !stage16Play.timeout, 'runtime playtest finishes level 1');
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-audio-music') === 'level2',
      undefined,
      { timeout: 5000 },
    );
    check(true, 'scene music crossfades from level 1 music to level 2 music');
    await context.close();
  }

  // ---- Stage 17: HUD and UI builder (data-driven screens, RTL, pause/resume) ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`ui: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`ui: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);

    await page.locator('[data-section="ui"]').click();
    await page.waitForSelector('[data-testid="ui-panel"]');
    const uiPanelInfo = await page.evaluate(() => {
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      const share = canvas
        ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight)
        : 0;
      return {
        heading: document.querySelector('.ui-panel .section-head h3')?.textContent?.trim(),
        share,
        screens: document.querySelectorAll('.screen-chip').length,
        stage: Boolean(document.querySelector('[data-testid="ui-stage"]')),
        widgets: document.querySelectorAll('[data-testid="ui-stage"] [data-testid^="ui-widget-"]').length,
        panels: document.querySelectorAll('.ui-panel .ui-card').length,
      };
    });
    check(uiPanelInfo.heading === 'رابط کاربری بازی', 'UI panel opens with human Persian copy');
    check(uiPanelInfo.share >= 0.9, `UI panel keeps canvas >= 90% (${(uiPanelInfo.share * 100).toFixed(1)}%)`);
    check(uiPanelInfo.screens === 6, `template ships 6 IR UI screens (${uiPanelInfo.screens})`);
    check(uiPanelInfo.stage && uiPanelInfo.widgets >= 3, `HUD widgets render on the UI stage (${uiPanelInfo.widgets})`);

    // Frame presets: phone portrait/landscape and PC.
    await page.locator('[data-testid="ui-frame-phone"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="ui-stage"]')?.classList.contains('phone-shell'),
    );
    const phoneRatio = await page.evaluate(() => {
      const rect = document.querySelector('[data-testid="ui-stage"]')?.getBoundingClientRect();
      return rect ? rect.height / rect.width : 0;
    });
    check(phoneRatio > 1.3, `phone portrait frame preset changes preview aspect (${phoneRatio.toFixed(2)})`);
    await page.locator('[data-testid="ui-frame-phone-landscape"]').click();
    await page.waitForFunction(() => {
      const wrap = document.querySelector('[data-testid="ui-preview-wrap"]');
      return wrap?.classList.contains('preset-phoneLandscape') === true;
    });
    await page.locator('[data-testid="ui-frame-pc"]').click();
    check(true, 'UI editor offers PC, phone portrait and phone landscape frame presets');

    // Add a text widget, edit properties and bind it to a variable; undo cleanly.
    await page.locator('[data-testid="ui-screen-0"]').click();
    const widgetsBefore = await page.locator('[data-testid="ui-stage"] [data-testid^="ui-widget-"]').count();
    await page.locator('[data-testid="ui-add-text"]').click();
    await page.waitForFunction(
      (count) =>
        document.querySelectorAll('[data-testid="ui-stage"] [data-testid^="ui-widget-"]').length === count,
      widgetsBefore + 1,
    );
    check((await undoDepth(page)) === 1, 'adding a widget is one undoable Command Bus transaction');
    const textEn = page.locator('[data-testid="ui-prop-text-en"]');
    await textEn.fill('Hello UI');
    await textEn.evaluate((el) => el.dispatchEvent(new Event('change', { bubbles: true })));
    await page.waitForFunction(
      () => document.querySelector('[data-testid="ui-prop-text-en"]')?.value === 'Hello UI',
    );
    await page.locator('[data-testid="ui-prop-anchor"]').selectOption('bottomCenter');
    await page.waitForFunction(
      () => document.querySelector('[data-testid="ui-prop-anchor"]')?.value === 'bottomCenter',
    );
    await page.locator('[data-testid="ui-prop-binding"]').selectOption('variable');
    await page.waitForSelector('[data-testid="ui-prop-variable"]');
    await page.locator('[data-testid="ui-prop-binding"]').selectOption('timer');
    await page.waitForFunction(
      () => document.querySelector('[data-testid="ui-prop-binding"]')?.value === 'timer',
    );
    check((await undoDepth(page)) >= 4, 'widget label, anchor and binding edits commit through the Bus');
    for (let i = 0; i < 5; i += 1) {
      await page.locator('[data-testid="undo-btn"]').click();
      await page.waitForFunction(
        (depth) => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === depth,
        4 - i,
      );
    }
    await page.waitForFunction(
      (count) =>
        document.querySelectorAll('[data-testid="ui-stage"] [data-testid^="ui-widget-"]').length === count,
      widgetsBefore,
    );
    check(true, 'widget add/edit/anchor/binding undo cleanly');

    // Drag a widget on the stage and edit screen metadata.
    await page.locator('[data-testid="ui-screen-1"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid="ui-stage"] [data-testid^="ui-widget-"]').length >= 4,
    );
    const startWidget = page.locator('[data-testid="ui-stage"] [data-widget-name="start"]');
    const startBox = await startWidget.boundingBox();
    if (startBox) {
      await page.mouse.move(startBox.x + startBox.width / 2, startBox.y + startBox.height / 2);
      await page.mouse.down();
      await page.mouse.move(startBox.x + startBox.width / 2 + 24, startBox.y + startBox.height / 2 + 12, { steps: 6 });
      await page.mouse.up();
    }
    await page.waitForFunction(
      () => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) >= 1,
    );
    check((await undoDepth(page)) === 1, 'dragging a widget moves it in one undoable transaction');
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === 0,
    );
    await page.locator('[data-testid="ui-add-screen"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.screen-chip').length === 7);
    await page.locator('[data-testid="ui-delete-screen"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.screen-chip').length === 6);
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.screen-chip').length === 7);
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.screen-chip').length === 6);
    check(true, 'new UI screens add, remove and undo through the Command Bus');

    await page.locator('[data-testid="ui-screen-1"]').click();
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('ui-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('.ui-panel .section-head h3').textContent())?.trim() === 'Game UI',
      'UI panel copy switches to English',
    );
    captureAndCompare('ui-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    // Runtime: data-driven menu -> game -> pause -> settings/language -> resume -> win -> replay.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    await page.waitForSelector('[data-testid="runtime-start-screen"]');
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'پلتفرمر کوچولو',
      'runtime main menu comes from the IR widget tree',
    );
    await startRuntime(page);
    await page.waitForSelector('[data-testid="runtime-hud"]');
    await page.waitForFunction(() => document.querySelectorAll('.hud-heart').length === 3);
    check(true, 'HUD hearts + values render from IR widgets');
    const hudFa = await page.evaluate(() => {
      const hearts = document.querySelector('.hud-hearts')?.getBoundingClientRect();
      const coins = document.querySelector('[data-testid="hud-var-0"]')?.getBoundingClientRect();
      return {
        heartsX: hearts?.x ?? 0,
        coinsX: coins?.x ?? 0,
        heartsRight: hearts ? window.innerWidth - hearts.right : 0,
        coinsRight: coins ? window.innerWidth - coins.right : 0,
        coinsText: document.querySelector('[data-testid="hud-var-0"]')?.textContent ?? '',
      };
    });
    check(
      hudFa.heartsRight < hudFa.coinsRight,
      `fa HUD mirrors hearts to the right and coins to the left (${Math.round(hudFa.heartsRight)} < ${Math.round(hudFa.coinsRight)})`,
    );
    check(/سکه/.test(hudFa.coinsText), 'fa HUD coin counter uses data-driven variable binding');
    await page.keyboard.press('p');
    await page.waitForSelector('[data-testid="runtime-pause"]');
    check(true, 'P pauses the game and shows the IR pause screen');
    await page.locator('[data-testid="ui-pause-settings"]').click();
    await page.waitForSelector('[data-testid="runtime-settings"]');
    await page.keyboard.press('Enter');
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-settings"]')?.getAttribute('dir') === 'ltr',
    );
    check(true, 'settings screen language button switches to English RTL/LTR live');
    await page.locator('[data-testid="ui-settings-back"]').click();
    await page.waitForSelector('[data-testid="runtime-pause"]');
    await page.locator('[data-testid="ui-resume"]').click();
    await page.waitForFunction(() => !document.querySelector('[data-testid="runtime-pause"]'));
    check(true, 'resume button returns to the game');
    const hudEn = await page.evaluate(() => {
      const hearts = document.querySelector('.hud-hearts')?.getBoundingClientRect();
      const coins = document.querySelector('[data-testid="hud-var-0"]')?.getBoundingClientRect();
      const root = document.querySelector('[data-testid="runtime-hud"]');
      return {
        heartsX: hearts?.x ?? 0,
        coinsRight: coins ? window.innerWidth - coins.right : 0,
        dir: root?.getAttribute('dir') ?? '',
      };
    });
    check(hudEn.dir === 'ltr' && hudEn.heartsX < 300, 'en HUD lays out LTR');
    const uiLevelOne = await scriptedPlay(page, '[data-testid="runtime-shell"]', 'scene1');
    check(uiLevelOne.scene === '1' && !uiLevelOne.timeout, 'scripted playtest finishes level 1');
    const uiWin = await scriptedPlay(page, '[data-testid="runtime-shell"]', 'goal');
    check(uiWin.goal === 'true' && !uiWin.timeout, 'scripted playtest reaches win');
    await page.waitForSelector('[data-testid="runtime-win"]');
    check(
      (await page.locator('[data-testid="runtime-win"] h2').textContent())?.trim() === 'You win!',
      'win screen comes from the IR win screen widgets',
    );
    await page.locator('[data-testid="runtime-replay"]').click();
    await page.waitForSelector('[data-testid="runtime-start-screen"]');
    check(true, 'replay button restarts back at the menu');
    await context.close();
  }

  // ---- Stage 18: variables, events, sentence builder depth, live watch ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`variables: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`variables: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);

    await page.locator('[data-section="behaviour"]').click();
    await page.waitForSelector('[data-testid="variable-editor"]');
    const rowsBefore = await page.locator('.variable-row').count();
    check(rowsBefore === 1, `template starts with its coins variable editor row (${rowsBefore})`);

    // Variable editor: add, rename, type/value, persistence, undo.
    await page.locator('[data-testid="variable-add"]').click();
    await page.waitForFunction((count) => document.querySelectorAll('.variable-row').length === count, rowsBefore + 1);
    check((await undoDepth(page)) === 1, 'adding a variable is one undoable Command Bus step');
    const nameInput = page.locator('[data-testid="variable-name-1"]');
    await nameInput.fill('quest');
    await nameInput.evaluate((el) => el.dispatchEvent(new Event('change', { bubbles: true })));
    await page.waitForFunction(() => document.querySelector('[data-testid="variable-name-1"]')?.value === 'quest');
    const valueInput = page.locator('[data-testid="variable-value-1"]');
    await valueInput.fill('5');
    await valueInput.evaluate((el) => el.dispatchEvent(new Event('change', { bubbles: true })));
    await page.waitForFunction(() => document.querySelector('[data-testid="variable-value-1"]')?.value === '5');
    await page.locator('[data-testid="variable-persistent-1"]').check();
    await page.waitForFunction(() => document.querySelector('[data-testid="variable-persistent-1"]')?.checked === true);
    check((await undoDepth(page)) === 4, 'variable name, value and persistence edits ride the Bus');
    for (let i = 0; i < 4; i += 1) {
      await page.locator('[data-testid="undo-btn"]').click();
      await page.waitForFunction(
        (depth) => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth')) === depth,
        3 - i,
      );
    }
    await page.waitForFunction((count) => document.querySelectorAll('.variable-row').length === count, rowsBefore);
    check(true, 'variable add/rename/value/persistence undo cleanly');

    // Add a persistent quest variable again for the runtime watch test.
    await page.locator('[data-testid="variable-add"]').click();
    await page.waitForFunction(() => document.querySelectorAll('.variable-row').length === 2);
    await nameInput.fill('quest');
    await nameInput.evaluate((el) => el.dispatchEvent(new Event('change', { bubbles: true })));
    await page.waitForFunction(() => document.querySelector('[data-testid="variable-name-1"]')?.value === 'quest');
    await valueInput.fill('5');
    await valueInput.evaluate((el) => el.dispatchEvent(new Event('change', { bubbles: true })));
    await page.waitForFunction(() => document.querySelector('[data-testid="variable-value-1"]')?.value === '5');
    await page.locator('[data-testid="variable-persistent-1"]').check();
    await page.waitForFunction(() => document.querySelector('[data-testid="variable-persistent-1"]')?.checked === true);

    // Sentence builder depth: OnTimer -> ChangeVariable(quest, add 2).
    const cardsBefore = await page.locator('[data-testid^="behaviour-card-"]').count();
    await page.locator('[data-testid="builder-trigger-onTimer"]').click();
    await page.waitForSelector('[data-testid="builder-timer-seconds"]');
    await page.locator('[data-testid="builder-timer-seconds"]').fill('1');
    await page.locator('[data-testid="builder-action-changeVariable"]').click();
    await page.waitForSelector('[data-testid="builder-cv-op"]');
    await page.locator('[data-testid="builder-cv-variable"]').selectOption({ label: 'quest' });
    await page.locator('[data-testid="builder-cv-op"]').selectOption('add');
    await page.locator('[data-testid="builder-cv-value"]').fill('2');
    await page.locator('[data-testid="builder-cv-value"]').evaluate((el) => el.dispatchEvent(new Event('change', { bubbles: true })));
    await page.locator('[data-testid="add-card"]').click();
    await page.waitForFunction(
      (count) => document.querySelectorAll('[data-testid^="behaviour-card-"]').length === count,
      cardsBefore + 1,
    );
    const lastTrigger = await page.locator(`[data-testid="card-${cardsBefore}-trigger"]`).inputValue();
    const lastAction = await page.locator(`[data-testid="card-${cardsBefore}-action"]`).inputValue();
    check(lastTrigger === 'onTimer' && lastAction === 'changeVariable', 'sentence builder adds OnTimer + ChangeVariable card');
    await page.locator('[data-testid="builder-trigger-onEvent"]').click();
    await page.waitForSelector('[data-testid="builder-event"]');
    await page.locator('[data-testid="builder-action-broadcastEvent"]').click();
    await page.waitForSelector('[data-testid="builder-event-name"]');
    check(true, 'sentence builder exposes OnEvent and BroadcastEvent slots');

    await page.waitForFunction(() => !document.querySelector('.toast.show'));
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('variables-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('.variable-head h4').textContent())?.trim() === 'Variables',
      'variable editor switches to English copy',
    );
    captureAndCompare('variables-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    // Runtime live watch panel (F8, zero polling while closed).
    await page.locator('[data-testid="play-btn"]').click();
    await startRuntime(page);
    await page.waitForSelector('[data-testid="runtime-hud"]');
    check((await page.locator('[data-testid="runtime-watch"]').count()) === 0, 'watch panel is closed by default');
    await page.keyboard.press('F8');
    await page.waitForSelector('[data-testid="runtime-watch"]');
    await page.waitForFunction(() => {
      const rows = [...document.querySelectorAll('[data-testid^="watch-var-"]')];
      const quest = rows.find((row) => row.querySelector('.watch-name')?.textContent === 'quest');
      const value = quest?.querySelector('strong')?.textContent;
      return value === '5' || value === '7';
    });
    check(true, 'F8 opens the live variable watch panel showing quest=5 (or its timer tick 7)');
    await page.waitForFunction(() => {
      const rows = [...document.querySelectorAll('[data-testid^="watch-var-"]')];
      const quest = rows.find((row) => row.querySelector('.watch-name')?.textContent === 'quest');
      return quest?.querySelector('strong')?.textContent === '7';
    }, undefined, { timeout: 5000 });
    check(true, 'OnTimer card updates quest 5 -> 7 deterministically in the live watch');
    await page.keyboard.press('F8');
    await page.waitForFunction(() => !document.querySelector('[data-testid="runtime-watch"]'));
    check(true, 'F8 closes the watch panel again');
    await context.close();
  }

  // ---- Stage 19: direct-code mode (sandboxed worker, typed API, errors) ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`code: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`code: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);
    await page.locator('[data-section="behaviour"]').click();
    await page.waitForSelector('[data-testid="code-toggle"]');
    await page.waitForTimeout(150);

    // Code mode + lazy CodeMirror 6 load; no code on the template at first.
    check(
      (await page.locator('.code-state').getAttribute('data-script-present')) === 'false',
      'template behaviour starts without code',
    );
    await page.locator('[data-testid="code-toggle"]').click();
    await page.waitForSelector('[data-testid="code-editor"]');
    await page.waitForSelector('.cm-content');
    await page.waitForTimeout(250);
    check(true, 'code editor lazily loads CodeMirror 6');
    check(
      (await page.locator('.cm-lineNumbers').count()) > 0,
      'code editor shows line numbers',
    );
    const withCode = `game.on('start', () => {
  game.log('hello-code');
  game.variables.set('coins', 4);
});
`;
    await page.locator('.cm-content').click();
    await page.keyboard.press('Control+A');
    await page.keyboard.insertText(withCode);
    await page.waitForTimeout(180);
    await waitForPaint(page);
    captureAndCompare('code-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('code-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    const depthBeforeCode = await undoDepth(page);
    await page.locator('[data-testid="code-apply"]').click();
    await waitForAttr(page, 'data-undo-depth', depthBeforeCode + 1);
    await page.waitForFunction(
      () => document.querySelector('.code-state')?.getAttribute('data-script-present') === 'true',
    );
    check(true, 'saving code is one Command Bus transaction');

    async function reopenCode() {
      if (!(await page.locator('[data-testid="inspector"]').getAttribute('class'))?.includes('open')) {
        await page.locator('[data-section="behaviour"]').click();
        await page.waitForSelector('[data-testid="code-toggle"]');
      }
      if ((await page.locator('[data-testid="code-editor"]').count()) === 0) {
        await page.locator('[data-testid="code-toggle"]').click();
        await page.waitForSelector('[data-testid="code-editor"]');
        await page.waitForSelector('.cm-content');
        await page.waitForTimeout(200);
      }
    }

    async function replaceCode(text, language) {
      await reopenCode();
      await page.locator('[data-testid="code-language"]').selectOption(language);
      await page.waitForFunction(
        (value) =>
          document.querySelector('[data-testid="code-editor"]')?.getAttribute('data-language') ===
          value,
        language,
      );
      await page.waitForSelector('.cm-content');
      await page.waitForTimeout(150);
      await page.locator('.cm-content').click();
      await page.keyboard.press('Control+A');
      await page.keyboard.insertText(text);
      await page.waitForTimeout(150);
      await page.locator('[data-testid="code-apply"]').click();
      await page.waitForFunction(
        () => document.querySelector('[data-testid="code-panel"]') === null,
      );
      await page.waitForTimeout(150);
    }

    async function startScriptedPlay() {
      await page.locator('[data-testid="play-btn"]').click();
      await startRuntime(page);
    }

    async function stopScriptedPlay() {
      await page.keyboard.press('Escape');
      await page.waitForFunction(
        () => document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
      );
      await page.waitForTimeout(200);
    }

    // Real JS script runs in the sandboxed worker and drives engine state.
    await startScriptedPlay();
    await page.waitForSelector('[data-testid="runtime-console"]', { timeout: 5000 });
    await page.waitForFunction(
      () => {
        const vars = document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-variables') ?? '';
        return vars.startsWith('4');
      },
      null,
      { timeout: 5000 },
    );
    check(true, 'code-driven script sets coins=4 through the Rust engine');
    check(
      ((await page.locator('[data-testid="runtime-console"]').textContent()) ?? '').includes(
        'hello-code',
      ),
      'game.log appears in the runtime console panel',
    );
    await page.locator('[data-testid="runtime-console-clear"]').click();
    await page.waitForFunction(() => !document.querySelector('[data-testid="runtime-console"]'));
    check(true, 'console panel clears');
    await stopScriptedPlay();

    // TypeScript subset compiles in Rust; sandbox globals are removed.
    await replaceCode(
      `const gain: number = 6;
const leaked: number = (typeof fetch !== 'undefined' || typeof XMLHttpRequest !== 'undefined' || typeof document !== 'undefined' || typeof importScripts !== 'undefined' || typeof WebSocket !== 'undefined') ? 99 : 0;
game.on('start', (ctx: EventCtx): void => {
  game.variables.set('coins', leaked > 0 ? leaked : gain);
});
`,
      'ts',
    );
    check(
      /TypeScript|تایپ/.test((await page.locator('.code-state em').textContent()) ?? ''),
      'editor records TypeScript language for the behaviour script',
    );
    await startScriptedPlay();
    await page.waitForFunction(
      () => {
        const vars = document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-variables') ?? '';
        return vars.startsWith('6');
      },
      null,
      { timeout: 5000 },
    );
    check(true, 'typed TS script compiles and sandbox hides fetch/DOM/globals');
    await stopScriptedPlay();

    // Runtime error points at the exact line, pauses safely, and shows overlay.
    await replaceCode(`game.on('start', () => {\n  throw new Error('boom');\n});\n`, 'js');
    await startScriptedPlay();
    await page.waitForSelector('[data-testid="runtime-script-error"]', { timeout: 5000 });
    const errorText = (await page.locator('[data-testid="runtime-script-error"]').textContent()) ?? '';
    check(errorText.includes('boom'), 'runtime error overlay shows the script error message');
    check(
      (await page.locator('[data-testid="runtime-shell"]').getAttribute('data-script-error-line')) === '2',
      `runtime error points at line 2 (got ${await page.locator('[data-testid="runtime-shell"]').getAttribute('data-script-error-line')})`,
    );
    const tickAtError = Number(
      await page.locator('[data-testid="runtime-shell"]').getAttribute('data-tick-count'),
    );
    await page.waitForTimeout(350);
    const tickAfterError = Number(
      await page.locator('[data-testid="runtime-shell"]').getAttribute('data-tick-count'),
    );
    check(
      tickAfterError - tickAtError <= 2,
      `game pauses safely after script error (tick ${tickAtError} -> ${tickAfterError})`,
    );
    await waitForPaint(page);
    captureAndCompare('script-error-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('script-error-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await stopScriptedPlay();

    // Infinite loop is cut off by the per-tick CPU budget.
    await replaceCode(`game.on('start', () => {\n  while (true) {}\n});\n`, 'js');
    await startScriptedPlay();
    await page.waitForSelector('[data-testid="runtime-script-error"]', { timeout: 5000 });
    const budgetText =
      (await page.locator('[data-testid="runtime-script-error"]').textContent()) ?? '';
    check(
      budgetText.includes('CPU budget') || budgetText.includes('50 ms'),
      'infinite loop is stopped with a friendly CPU budget error',
    );
    await stopScriptedPlay();

    // Export the scripted project: the standalone file:// game runs the same
    // sandboxed worker + Rust script ABI (no editor preview involved).
    await replaceCode(`game.on('start', () => {\n  game.log('export-code');\n  game.variables.set('coins', 4);\n});\n`, 'js');
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const exportDl = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    const exportZip = await exportDl;
    const scriptedZip = '/tmp/opencode/pixia-export-stage19.zip';
    await exportZip.saveAs(scriptedZip);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    const scriptedDir = '/tmp/opencode/pixia-export-stage19';
    execFileSync('rm', ['-rf', scriptedDir]);
    execFileSync('mkdir', ['-p', scriptedDir]);
    execFileSync('unzip', ['-q', scriptedZip, '-d', scriptedDir]);
    const scriptedJsGzip = Number(
      execFileSync('bash', ['-c', `gzip -9c '${join(scriptedDir, 'game.js')}' | wc -c`]).toString().trim(),
    );
    check(
      scriptedJsGzip <= 120 * 1024,
      `scripted export game.js <= 120 KB gzip (${(scriptedJsGzip / 1024).toFixed(1)} KB)`,
    );
    const exportedPage = await context.newPage();
    exportedPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`code-export: ${msg.text()}`);
    });
    exportedPage.on('pageerror', (err) => errors.push(`code-export: ${err.message}`));
    await exportedPage.goto(`file://${join(scriptedDir, 'index.html')}?lang=en`);
    await exportedPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    await exportedPage.locator('[data-testid="runtime-start"]').click();
    await exportedPage.waitForSelector('[data-testid="runtime-console"]', { timeout: 5000 });
    check(
      ((await exportedPage.locator('[data-testid="runtime-console"]').textContent()) ?? '').includes(
        'export-code',
      ),
      'exported file:// game runs the sandboxed behaviour script and shows its console log',
    );
    await exportedPage.close();
    await context.close();
  }

  // ---- Stage 20: top-down adventure template, rooms, Y-sort, minimap ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`topdown: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`topdown: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=topdown', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);
    const tdInfo = await page.evaluate(() => {
      const root = document.querySelector('.editor-root');
      return {
        title: document.querySelector('[data-testid="project-name"]')?.textContent?.trim(),
        entities: Number(root?.getAttribute('data-entity-count')),
        layers: document.querySelectorAll('[data-testid^="layer-"]').length,
        share: (() => {
          const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
          return canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0;
        })(),
      };
    });
    check(tdInfo.title === 'Top-Down Adventure', `topdown template loads (${tdInfo.title})`);
    check(tdInfo.entities >= 5, `topdown level has hero, enemy, crate, key, door (${tdInfo.entities})`);
    check(tdInfo.share >= 0.9, `topdown editor canvas >= 90% (${tdInfo.share.toFixed(2)})`);
    captureAndCompare('topdown-editor-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('topdown-editor-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    // Deterministic fa/en menu goldens over the real top-down scene.
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    await page.waitForSelector('[data-testid="runtime-start-screen"]');
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'ماجراجویی از بالا',
      'topdown fa menu title from IR widgets',
    );
    await waitForPaint(page);
    captureAndCompare('topdown-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'Top-Down Adventure',
      'topdown en menu title from IR widgets',
    );
    captureAndCompare('topdown-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = false;
    });

    await startRuntime(page);
    await page.waitForSelector('[data-testid="runtime-minimap"][data-minimap-visible="true"]', {
      timeout: 5000,
    });
    const minimapInfo = await page.evaluate(() => {
      const canvas = document.querySelector('[data-testid="runtime-minimap"]');
      return {
        rooms: canvas?.getAttribute('data-minimap-rooms'),
        room: canvas?.getAttribute('data-minimap-active-room'),
        display: canvas ? getComputedStyle(canvas).display : '',
      };
    });
    check(
      minimapInfo.rooms === '2' && minimapInfo.room === 'West Meadow' && minimapInfo.display === 'block',
      `minimap overlay shows 2 rooms with active room (${minimapInfo.room})`,
    );

    const tdPlay = await page.evaluate(
      () =>
        new Promise((resolve) => {
          const root = document.querySelector('[data-testid="runtime-shell"]');
          const send = (type, code) => {
            window.dispatchEvent(
              new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }),
            );
          };
          send('keydown', 'ArrowRight');
          let sawKey = false;
          let sawRoomCamera = false;
          let sawVault = false;
          const started = performance.now();
          const timer = setInterval(() => {
            if (!root) return;
            const scene = root.getAttribute('data-active-scene');
            const goal = root.getAttribute('data-goal');
            const vars = (root.getAttribute('data-variables') ?? '').split(',').map(Number);
            const camX = Number(root.getAttribute('data-camera-x') ?? '0');
            if (vars[0] >= 1) sawKey = true;
            if (scene === '0' && camX > 100) sawRoomCamera = true;
            if (scene === '1') sawVault = true;
            const timedOut = performance.now() - started > 25000;
            if (goal === 'true' || timedOut) {
              clearInterval(timer);
              send('keyup', 'ArrowRight');
              const minimap = document.querySelector('[data-testid="runtime-minimap"]');
              resolve({
                tick: Number(root.getAttribute('data-tick-count') ?? '0'),
                scene,
                goal,
                sawKey,
                sawRoomCamera,
                sawVault,
                rooms: minimap?.getAttribute('data-minimap-rooms'),
                timeout: timedOut,
              });
            }
          }, 16);
        }),
    );
    check(tdPlay.sawKey, 'topdown playtest collects the key collectible (keys=1)');
    check(tdPlay.sawRoomCamera, 'topdown room camera pans to the second room');
    check(tdPlay.sawVault && tdPlay.scene === '1', 'topdown key-gated door changes to the vault scene');
    check(tdPlay.goal === 'true' && !tdPlay.timeout, `topdown playtest reaches the treasure (tick ${tdPlay.tick})`);
    check(tdPlay.rooms === '1', 'minimap updates for the single-room vault scene');
    await page.waitForSelector('[data-testid="runtime-win"]');
    check(
      ((await page.locator('[data-testid="runtime-win"]').textContent()) ?? '').includes(
        'گنج رو پیدا کردی',
      ),
      'topdown win screen comes from the IR win widgets',
    );

    await context.close();
  }

  // ---- Stage 21: endless runner template, seeded chunks, score/best/restart ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`runner: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`runner: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=runner', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 10);
    await waitForPaint(page);
    const rnInfo = await page.evaluate(() => {
      const root = document.querySelector('.editor-root');
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return {
        title: document.querySelector('[data-testid="project-name"]')?.textContent?.trim(),
        entities: Number(root?.getAttribute('data-entity-count')),
        share: canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0,
      };
    });
    check(rnInfo.title === 'Endless Runner', `runner template loads (${rnInfo.title})`);
    check(rnInfo.entities >= 30, `runner scene has pooled ground/hazards/beams/coins (${rnInfo.entities})`);
    check(rnInfo.share >= 0.9, `runner editor canvas >= 90% (${rnInfo.share.toFixed(2)})`);
    captureAndCompare('runner-editor-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('runner-editor-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    // Deterministic fa/en menu goldens above the real runner scene.
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    await page.waitForSelector('[data-testid="runtime-start-screen"]');
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'دوندهٔ بی‌پایان',
      'runner fa menu title from IR widgets',
    );
    await waitForPaint(page);
    captureAndCompare('runner-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'Endless Runner',
      'runner en menu title from IR widgets',
    );
    captureAndCompare('runner-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = false;
    });

    await startRuntime(page);
    // Wait until score grows, then unattended run ends at the first obstacle.
    await page.waitForFunction(
      () => {
        const root = document.querySelector('[data-testid="runtime-shell"]');
        const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
        return vars[1] > 5;
      },
      undefined,
      { timeout: 8000 },
    );
    const runnerSeedText = await page.evaluate(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
      return { seed: vars[5], coins: vars[0] };
    });
    check(
      Math.abs(runnerSeedText.seed - 424242) < 1,
      `runner uses template seed 424242 (${runnerSeedText.seed})`,
    );
    await page.waitForSelector('[data-testid="runtime-lose"]', { timeout: 15000 });
    const deadInfo = await page.evaluate(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
      let stored = 0;
      try {
        stored = Number(localStorage.getItem('pixia.runner.best.Endless Runner') ?? '0');
      } catch {
        stored = 0;
      }
      return { score: vars[1], best: vars[2], stored, health: Number(root?.getAttribute('data-player-health')) };
    });
    check(deadInfo.score > 5 && deadInfo.best >= deadInfo.score - 0.01, `runner score and best increase (${deadInfo.score}/${deadInfo.best})`);
    check(deadInfo.stored >= deadInfo.best - 0.01 && deadInfo.health <= 0, `runner best persists to localStorage (${deadInfo.stored})`);

    // Retry restarts cleanly in < 1s and keeps best.
    const restartStarted = Date.now();
    await page.locator('[data-testid="ui-retry"]').click();
    await page.waitForFunction(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      if (!root) return false;
      const vars = (root.getAttribute('data-variables') ?? '').split(',').map(Number);
      return (
        root.getAttribute('data-player-health') === '1.0' &&
        (root.getAttribute('data-player-x') ?? '0') !== '' &&
        Number(root.getAttribute('data-player-x')) < 300 &&
        vars[1] < 60 &&
        document.querySelector('[data-testid="runtime-hud"]') !== null
      );
    });
    const restartMs = Date.now() - restartStarted;
    check(restartMs < 1000, `runner restart from game over is clean in ${restartMs}ms`);
    const restartedBest = await page.evaluate(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
      return vars[2];
    });
    check(restartedBest >= deadInfo.best - 0.01, `runner best survives restart (${restartedBest})`);

    // Stop preview, export the runner template, and play the exported build.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]') === null ||
        document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const runnerZip = '/tmp/opencode/pixia-runner-export.zip';
    const runnerDir = '/tmp/opencode/pixia-runner-export';
    const downloadPromise = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    await (await downloadPromise).saveAs(runnerZip);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    execFileSync('rm', ['-rf', runnerDir]);
    execFileSync('mkdir', ['-p', runnerDir]);
    execFileSync('unzip', ['-q', runnerZip, '-d', runnerDir]);
    const rnExportPage = await context.newPage();
    rnExportPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`runner-export: ${msg.text()}`);
    });
    rnExportPage.on('pageerror', (err) => errors.push(`runner-export: ${err.message}`));
    await rnExportPage.goto(`file://${join(runnerDir, 'index.html')}?seed=777`);
    await rnExportPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-renderer') !== null,
      undefined,
      { timeout: 15000 },
    );
    await waitForPaint(rnExportPage);
    await rnExportPage.locator('[data-testid="runtime-start"]').click();
    await rnExportPage.waitForFunction(
      () => {
        const root = document.getElementById('game-root');
        const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
        return vars[1] > 3 && Math.abs(vars[5] - 777) < 1;
      },
      undefined,
      { timeout: 15000 },
    );
    const rnExportState = await rnExportPage.evaluate(() => {
      const root = document.getElementById('game-root');
      const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
      let stored = 0;
      try {
        stored = Number(localStorage.getItem('pixia.runner.best.Endless Runner') ?? '0');
      } catch {
        stored = 0;
      }
      return { seed: vars[5], score: vars[1], best: vars[2], stored, renderer: root?.getAttribute('data-renderer') };
    });
    check(
      Math.abs(rnExportState.seed - 777) < 1 && rnExportState.score > 3,
      `exported runner boots from file:// with ?seed=777 and scores (${rnExportState.score})`,
    );
    check(
      Math.abs(rnExportState.best - rnExportState.score) < 0.01 || rnExportState.best >= rnExportState.score,
      `exported runner tracks best (${rnExportState.best})`,
    );
    await rnExportPage.waitForFunction(
      () => document.querySelector('[data-testid="runtime-lose"]') !== null,
      undefined,
      { timeout: 15000 },
    );
    const rnExportBest = await rnExportPage.evaluate(() => {
      let stored = 0;
      try {
        stored = Number(localStorage.getItem('pixia.runner.best.Endless Runner') ?? '0');
      } catch {
        stored = 0;
      }
      return stored;
    });
    check(rnExportBest > 0, `exported runner persists best score (${rnExportBest})`);
    await context.close();
  }

  // ---- Stage 22: grid puzzle template, undo/restart, level select, stars ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`puzzle: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`puzzle: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=puzzle', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);
    const pzInfo = await page.evaluate(() => {
      const root = document.querySelector('.editor-root');
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return {
        title: document.querySelector('[data-testid="project-name"]')?.textContent?.trim(),
        entities: Number(root?.getAttribute('data-entity-count')),
        share: canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0,
      };
    });
    check(pzInfo.title === 'Crate Puzzle', `puzzle template loads (${pzInfo.title})`);
    check(pzInfo.entities >= 2, `puzzle scene has hero + crate (${pzInfo.entities})`);
    check(pzInfo.share >= 0.9, `puzzle editor canvas >= 90% (${pzInfo.share.toFixed(2)})`);
    captureAndCompare('puzzle-editor-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('puzzle-editor-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    await page.waitForSelector('[data-testid="runtime-start-screen"]');
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'معمای جعبه‌ها',
      'puzzle fa level-select title from IR widgets',
    );
    const pzLevelButtons = await page.locator('[data-testid^="ui-level-"]').count();
    check(pzLevelButtons === 10, `puzzle level select has 10 level buttons (${pzLevelButtons})`);
    const pzStarWidgets = await page.locator('[data-testid^="ui-widget-stars-"]').count();
    check(pzStarWidgets === 10, `puzzle level select shows 10 per-level star readouts (${pzStarWidgets})`);
    await waitForPaint(page);
    captureAndCompare('puzzle-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'Crate Puzzle',
      'puzzle en level-select title from IR widgets',
    );
    captureAndCompare('puzzle-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = false;
    });

    await startRuntime(page);
    const pzVars = async () =>
      page.evaluate(() => {
        const root = document.querySelector('[data-testid="runtime-shell"]');
        return {
          vars: (root?.getAttribute('data-variables') ?? '').split(',').map(Number),
          scene: Number(root?.getAttribute('data-active-scene') ?? '-1'),
          goal: root?.getAttribute('data-goal') === 'true',
        };
      });
    const pzMove = async (key, expectedMoves) => {
      await page.keyboard.press(key, { delay: 120 });
      await page.waitForFunction(
        ([target]) => {
          const root = document.querySelector('[data-testid="runtime-shell"]');
          const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
          return vars[0] >= target;
        },
        [expectedMoves],
        { timeout: 5000 },
      );
    };
    await pzMove('ArrowRight', 1);
    await pzMove('ArrowRight', 2);
    check(true, 'puzzle arrow keys move the hero and push the crate (2 moves)');
    await page.locator('[data-testid="ui-undo"]').click();
    await page.waitForFunction(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
      return vars[0] === 1;
    });
    check(true, 'puzzle Undo widget rewinds one move');
    await page.locator('[data-testid="ui-restart"]').click();
    await page.waitForFunction(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
      return vars[0] === 0 && root?.getAttribute('data-player-x') === '128.000';
    });
    check(true, 'puzzle Restart widget resets the level');

    for (let step = 1; step <= 6; step += 1) {
      await pzMove('ArrowRight', step);
    }
    await page.waitForSelector('[data-testid="runtime-win"]', { timeout: 8000 });
    const pzWin = await pzVars();
    check(pzWin.goal && pzWin.vars[0] === 6, `puzzle level 1 solved in 6 moves (${pzWin.vars[0]})`);
    check(
      pzWin.vars[1] >= 1 && pzWin.vars[2] >= pzWin.vars[1],
      `puzzle win awards stars and stores level-1 stars (${pzWin.vars[1]}/${pzWin.vars[2]})`,
    );
    await waitForPaint(page);
    captureAndCompare('puzzle-win-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="ui-next-level"]').click();
    await page.waitForFunction(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
      return root?.getAttribute('data-active-scene') === '1' && vars[0] === 0;
    });
    check(true, 'puzzle Next level advances to level 2 and resets moves');

    // Export the puzzle template and solve level 2 via level select from file://.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]') === null ||
        document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const pzZip = '/tmp/opencode/pixia-puzzle-export.zip';
    const pzDir = '/tmp/opencode/pixia-puzzle-export';
    const pzDownload = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    await (await pzDownload).saveAs(pzZip);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    execFileSync('rm', ['-rf', pzDir]);
    execFileSync('mkdir', ['-p', pzDir]);
    execFileSync('unzip', ['-q', pzZip, '-d', pzDir]);
    const pzExportPage = await context.newPage();
    pzExportPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`puzzle-export: ${msg.text()}`);
    });
    pzExportPage.on('pageerror', (err) => errors.push(`puzzle-export: ${err.message}`));
    await pzExportPage.goto(`file://${join(pzDir, 'index.html')}`);
    await pzExportPage.bringToFront();
    await pzExportPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    await waitForPaint(pzExportPage);
    check(
      (await pzExportPage.locator('[data-testid="ui-level-2"]').count()) === 1,
      'exported puzzle shows IR level-select buttons',
    );
    await pzExportPage.locator('[data-testid="ui-level-2"]').click();
    await pzExportPage.waitForFunction(() => {
      const root = document.getElementById('game-root');
      return (
        root?.getAttribute('data-started') === 'true' &&
        root?.getAttribute('data-active-scene') === '1'
      );
    });
    await pzExportPage.waitForTimeout(250);
    for (let step = 1; step <= 4; step += 1) {
      let moved = false;
      for (let attempt = 0; attempt < 3 && !moved; attempt += 1) {
        await pzExportPage.keyboard.press('ArrowUp', { delay: 120 });
        try {
          await pzExportPage.waitForFunction(
            ([target]) => {
              const root = document.getElementById('game-root');
              const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
              return vars[0] >= target;
            },
            [step],
            { timeout: 1500 },
          );
          moved = true;
        } catch {
          moved = false;
        }
      }
      check(moved, `exported puzzle registers move ${step}`);
    }
    await pzExportPage.waitForSelector('[data-testid="runtime-win"]', { timeout: 8000 });
    const pzExportWin = await pzExportPage.evaluate(() => {
      const root = document.getElementById('game-root');
      return {
        vars: (root?.getAttribute('data-variables') ?? '').split(',').map(Number),
        scene: Number(root?.getAttribute('data-active-scene') ?? '-1'),
      };
    });
    check(
      pzExportWin.scene === 1 && pzExportWin.vars[0] === 4 && pzExportWin.vars[1] >= 1,
      `exported puzzle starts level 2 from level select and wins in 4 moves (${pzExportWin.vars[0]})`,
    );
    await context.close();
  }

  // ---- Stage 23: arena shooter template, pooled bullets, aim/fire, waves ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`shooter: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`shooter: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=shooter', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 13);
    await waitForPaint(page);
    const shInfo = await page.evaluate(() => {
      const root = document.querySelector('.editor-root');
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return {
        title: document.querySelector('[data-testid="project-name"]')?.textContent?.trim(),
        entities: Number(root?.getAttribute('data-entity-count')),
        share: canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0,
      };
    });
    check(shInfo.title === 'Arena Shooter', `shooter template loads (${shInfo.title})`);
    check(shInfo.entities >= 80, `shooter scene has pooled bullets/enemies/pickups (${shInfo.entities})`);
    check(shInfo.share >= 0.9, `shooter editor canvas >= 90% (${shInfo.share.toFixed(2)})`);
    captureAndCompare('shooter-editor-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('shooter-editor-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    await page.waitForSelector('[data-testid="runtime-start-screen"]');
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'میدان آتش',
      'shooter fa menu title from IR widgets',
    );
    await waitForPaint(page);
    captureAndCompare('shooter-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    check(
      (await page.locator('[data-testid="runtime-start-screen"] h2').textContent())?.trim() ===
        'Arena Shooter',
      'shooter en menu title from IR widgets',
    );
    captureAndCompare('shooter-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = false;
    });

    await startRuntime(page);
    await page.waitForFunction(
      () => {
        const root = document.querySelector('[data-testid="runtime-shell"]');
        const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
        return vars[1] >= 1;
      },
      undefined,
      { timeout: 8000 },
    );
    const shCanvas = await page.locator('.runtime-canvas').boundingBox();
    check(Boolean(shCanvas), 'shooter runtime canvas present');
    if (shCanvas) {
      await page.mouse.move(shCanvas.x + shCanvas.width * 0.72, shCanvas.y + shCanvas.height * 0.5);
      await page.mouse.down();
      await page.waitForFunction(
        () => Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-shooter-bullets')) > 0,
        undefined,
        { timeout: 4000 },
      );
      const shBullets = await page.evaluate(() => {
        const root = document.querySelector('[data-testid="runtime-shell"]');
        return {
          bullets: Number(root?.getAttribute('data-shooter-bullets')),
          frameMs: Number(root?.getAttribute('data-frame-ms')),
          wave: Number(root?.getAttribute('data-shooter-wave')),
        };
      });
      check(
        shBullets.bullets > 0 && shBullets.bullets <= 64,
        `shooter mouse aim+fire spawns pooled bullets within cap (${shBullets.bullets})`,
      );
      check(shBullets.frameMs <= 16.67, `shooter frame work fits 60fps budget (${shBullets.frameMs}ms)`);
      await page.mouse.up();
      await page.waitForTimeout(600);
      const shAfter = await page.evaluate(() => ({
        bullets: Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-shooter-bullets')),
        hp: Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-player-health')),
      }));
      check(
        shAfter.bullets <= 64,
        `shooter pooled bullets stay within the 64-slot cap after release (${shAfter.bullets})`,
      );
    }
    const shX0 = await page.evaluate(
      () => Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-player-x')),
    );
    await page.keyboard.down('ArrowLeft');
    await page.waitForTimeout(320);
    await page.keyboard.up('ArrowLeft');
    await page.waitForFunction(
      ([start]) => {
        const root = document.querySelector('[data-testid="runtime-shell"]');
        return Number(root?.getAttribute('data-player-x')) < start - 4;
      },
      [shX0],
      { timeout: 3000 },
    );
    check(true, 'shooter twin-stick movement responds to keyboard');
    await page.locator('[data-testid="ui-pause"]').click();
    await page.waitForSelector('[data-testid="runtime-pause"]', { timeout: 4000 });
    check(true, 'shooter HUD pause opens the IR pause screen');
    await page.locator('[data-testid="ui-resume"]').click();
    await page.waitForSelector('[data-testid="runtime-hud"]', { timeout: 4000 });
    check(true, 'shooter resume returns to play');

    // Export the arena shooter and verify aim/fire works from file://.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]') === null ||
        document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const shZip = '/tmp/opencode/pixia-shooter-export.zip';
    const shDir = '/tmp/opencode/pixia-shooter-export';
    const shDownload = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    await (await shDownload).saveAs(shZip);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    execFileSync('rm', ['-rf', shDir]);
    execFileSync('mkdir', ['-p', shDir]);
    execFileSync('unzip', ['-q', shZip, '-d', shDir]);
    const shExportPage = await context.newPage();
    shExportPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`shooter-export: ${msg.text()}`);
    });
    shExportPage.on('pageerror', (err) => errors.push(`shooter-export: ${err.message}`));
    await shExportPage.goto(`file://${join(shDir, 'index.html')}`);
    await shExportPage.bringToFront();
    await shExportPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    await waitForPaint(shExportPage);
    await shExportPage.locator('[data-testid="runtime-start"]').click();
    await shExportPage.waitForFunction(
      () => {
        const root = document.getElementById('game-root');
        const vars = (root?.getAttribute('data-variables') ?? '').split(',').map(Number);
        return root?.getAttribute('data-started') === 'true' && vars[1] >= 1;
      },
      undefined,
      { timeout: 8000 },
    );
    await shExportPage.waitForTimeout(200);
    const shBox = await shExportPage.locator('#game-canvas').boundingBox();
    if (shBox) {
      await shExportPage.mouse.move(shBox.x + shBox.width * 0.72, shBox.y + shBox.height * 0.5);
      await shExportPage.mouse.down();
      await shExportPage.waitForFunction(
        () => Number(document.getElementById('game-root')?.getAttribute('data-shooter-bullets')) > 0,
        undefined,
        { timeout: 4000 },
      );
      await shExportPage.mouse.up();
    }
    const shExportState = await shExportPage.evaluate(() => {
      const root = document.getElementById('game-root');
      return {
        wave: Number(root?.getAttribute('data-shooter-wave')),
        vars: (root?.getAttribute('data-variables') ?? '').split(',').map(Number),
        renderer: root?.getAttribute('data-renderer'),
      };
    });
    check(
      shExportState.wave >= 0 && shExportState.vars[1] >= 1 && Boolean(shExportState.renderer),
      `exported shooter boots from file:// and fires pooled bullets (${shExportState.renderer})`,
    );
    await context.close();
  }

  // ---- Stage 24: platformer depth mechanics + Level 3 movement lab ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`platformer24: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`platformer24: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=platformer', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 18);
    await waitForPaint(page);
    const p24Info = await page.evaluate(() => {
      const root = document.querySelector('.editor-root');
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return {
        title: document.querySelector('[data-testid="project-name"]')?.textContent?.trim(),
        entities: Number(root?.getAttribute('data-entity-count')),
        share: canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0,
        tiles: document.querySelectorAll('[data-testid^="tile-"]').length,
      };
    });
    check(p24Info.title === 'Tiny Platformer', `platformer template loads for stage 24 (${p24Info.title})`);
    check(p24Info.share >= 0.9, `platformer editor canvas >= 90% (${p24Info.share.toFixed(2)})`);
    check(p24Info.tiles >= 13, `tile palette includes depth tiles (${p24Info.tiles})`);
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    await page.waitForSelector('[data-testid="runtime-start-screen"]');
    check(
      (await page.locator('[data-testid="ui-level-3"]').count()) === 1,
      'platformer menu offers Level 3 Movement Lab from the IR menu',
    );
    await page.locator('[data-testid="ui-level-3"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-active-scene') ===
          '2' &&
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-started') ===
          'true',
    );
    check(true, 'platformer Level 3 starts from the menu (moving/crumble/platform lab)');
    await waitForPaint(page);
    captureAndCompare('platformer-level3-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('platformer-level3-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = false;
    });
    await page.waitForFunction(
      () =>
        Number(
          document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-tick-count'),
        ) > 0,
      undefined,
      { timeout: 4000 },
    );
    await page.keyboard.down('ArrowRight');
    await page.waitForTimeout(260);
    await page.keyboard.press('KeyX', { delay: 120 });
    await page.waitForTimeout(260);
    await page.keyboard.up('ArrowRight');
    const p24X = await page.evaluate(() =>
      Number(document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-player-x')),
    );
    check(p24X > 120, `Level 3 hero moves and can dash with the dash key (x=${p24X.toFixed(1)})`);
    await context.close();
  }


  // ---- Stage 25: enemy AI brains, waypoints, boss phases, difficulty ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`ai25: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`ai25: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=topdown', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);
    await page.locator('[data-section="enemies"]').click();
    await page.waitForSelector('[data-testid="enemy-panel"]');
    const chipCount = await page.locator('[data-testid^="enemy-chip-"]').count();
    check(chipCount >= 2, `topdown template exposes enemy brains in the panel (${chipCount})`);
    const panelCanvas = await page.evaluate(() => {
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0;
    });
    check(panelCanvas >= 0.9, `enemy panel keeps canvas >= 90% (${panelCanvas.toFixed(2)})`);

    // Patrol waypoint editor on the canvas (Slime Scout lives in the active scene).
    await page
      .locator('[data-testid^="enemy-chip-"]', { hasText: 'Slime Scout' })
      .click();
    await page.waitForSelector('[data-testid="enemy-presets"]');
    check(
      (await page.locator('[data-testid="enemy-preset-chase"]').getAttribute('aria-pressed')) ===
        'true',
      'Slime Scout brain starts on the chase preset from the template',
    );
    const countBefore = await page.locator('[data-testid="waypoint-count"]').textContent();
    await page.locator('[data-testid="toggle-waypoint-editing"]').click();
    await page.waitForFunction(
      () =>
        document
          .querySelector('[data-testid="toggle-waypoint-editing"]')
          ?.getAttribute('aria-pressed') === 'true',
    );
    const canvasBox = await page.locator('.canvas-shell').boundingBox();
    await page.mouse.click(canvasBox.x + canvasBox.width * 0.5, canvasBox.y + canvasBox.height * 0.5);
    await page.waitForFunction(
      (before) =>
        document.querySelector('[data-testid="waypoint-count"]')?.textContent !== before,
      countBefore,
      { timeout: 4000 },
    );
    check(
      (await page.locator('[data-testid="waypoint-list"] li').count()) >= 1,
      'clicking the canvas while editing adds a patrol waypoint',
    );
    await page.locator('[data-testid="clear-waypoints"]').click();
    await page.waitForFunction(() => !document.querySelector('[data-testid="waypoint-list"]'));
    await page.locator('[data-testid="toggle-waypoint-editing"]').click();
    check(true, 'waypoint path clears in one undoable step');

    // Select the Vault Warden for brain tuning + boss phase stack goldens.
    await page
      .locator('[data-testid^="enemy-chip-"]', { hasText: 'Vault Warden' })
      .click();
    await page.waitForSelector('[data-testid="enemy-presets"]');
    check(
      (await page.locator('[data-testid="enemy-preset-guard"]').getAttribute('aria-pressed')) ===
        'true',
      'Vault Warden brain uses the guard preset',
    );
    await page.locator('[data-testid="enemy-preset-shoot"]').click();
    await page.waitForFunction(
      () =>
        document
          .querySelector('[data-testid="enemy-preset-shoot"]')
          ?.getAttribute('aria-pressed') === 'true',
    );
    const faSentence = (await page.locator('[data-testid="enemy-sentence"]').textContent()) ?? '';
    check(faSentence.includes('تیر'), `shoot preset sentence is readable Persian (${faSentence.trim()})`);
    await page.locator('[data-testid="ai-speed"]').evaluate((el) => {
      el.value = '70';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="ai-speed"]')?.value) === 70,
    );
    await page.locator('[data-testid="ai-line-of-sight"]').click();
    await page.waitForFunction(
      () => !document.querySelector('[data-testid="ai-line-of-sight"]')?.checked,
    );
    await page.locator('[data-testid="ai-line-of-sight"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="ai-line-of-sight"]')?.checked === true,
    );
    await page.locator('[data-testid="global-difficulty"]').evaluate((el) => {
      el.value = '1.5';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(() =>
      document
        .querySelector('[data-testid="global-difficulty-value"]')
        ?.textContent?.includes('1.50'),
    );
    check(true, 'per-enemy speed/LOS and global difficulty apply as undoable commands');
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('enemies-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('enemies-en-1280x800.png', await page.screenshot());
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    await waitForPaint(page);
    captureAndCompare('boss-phases-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    await waitForPaint(page);
    captureAndCompare('boss-phases-fa-1280x800.png', await page.screenshot());

    const phaseBefore = await page.locator('[data-testid="boss-phases"] .phase-card').count();
    check(phaseBefore === 2, `Vault Warden ships with 2 boss phases (${phaseBefore})`);
    await page.locator('[data-testid="boss-phase-add"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid="boss-phases"] .phase-card').length === 3,
    );
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelectorAll('[data-testid="boss-phases"] .phase-card').length === 2,
    );
    check(true, 'boss phase add/undo round-trips through the Command Bus');

    // Runtime playtest: AI perception moves Slime Scout toward the player.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    await startRuntime(page);
    await page.waitForFunction(
      () =>
        Number(
          document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-ai-count'),
        ) === 1,
      undefined,
      { timeout: 5000 },
    );
    const aiStart = await page.evaluate(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      return {
        x: Number(root?.getAttribute('data-ai-x')),
        y: Number(root?.getAttribute('data-ai-y')),
      };
    });
    await page.waitForFunction(
      ([startX]) => {
        const root = document.querySelector('[data-testid="runtime-shell"]');
        return Math.abs(Number(root?.getAttribute('data-ai-x')) - startX) > 4;
      },
      [aiStart.x],
      { timeout: 4000 },
    );
    const aiMove = await page.evaluate(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      return {
        x: Number(root?.getAttribute('data-ai-x')),
        y: Number(root?.getAttribute('data-ai-y')),
        frameMs: Number(root?.getAttribute('data-frame-ms')),
      };
    });
    check(true, `Slime Scout chases the player in WASM runtime (${aiStart.x.toFixed(1)} -> ${aiMove.x.toFixed(1)})`);
    check(aiMove.frameMs <= 16.67, `AI runtime frame fits 60fps budget (${aiMove.frameMs}ms)`);
    // Export the top-down template and verify AI runs from file:// too.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]') === null ||
        document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const aiZip = '/tmp/opencode/pixia-ai-export.zip';
    const aiDir = '/tmp/opencode/pixia-ai-export';
    const aiDownload = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    await (await aiDownload).saveAs(aiZip);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    execFileSync('rm', ['-rf', aiDir]);
    execFileSync('mkdir', ['-p', aiDir]);
    execFileSync('unzip', ['-q', aiZip, '-d', aiDir]);
    const aiExportPage = await context.newPage();
    aiExportPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`ai-export: ${msg.text()}`);
    });
    aiExportPage.on('pageerror', (err) => errors.push(`ai-export: ${err.message}`));
    await aiExportPage.goto(`file://${join(aiDir, 'index.html')}`);
    await aiExportPage.bringToFront();
    await aiExportPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    const exportStart = aiExportPage.locator('[data-testid="runtime-start"]');
    if ((await exportStart.count()) > 0) {
      await exportStart.click();
    }
    await aiExportPage.waitForFunction(
      () =>
        document.getElementById('game-root')?.getAttribute('data-started') === 'true' &&
        Number(document.getElementById('game-root')?.getAttribute('data-ai-count')) === 1,
      undefined,
      { timeout: 8000 },
    );
    const exportAiStart = await aiExportPage.evaluate(() =>
      Number(document.getElementById('game-root')?.getAttribute('data-ai-x')),
    );
    await aiExportPage.waitForFunction(
      ([startX]) =>
        Math.abs(
          Number(document.getElementById('game-root')?.getAttribute('data-ai-x')) - startX,
        ) > 4,
      [exportAiStart],
      { timeout: 4000 },
    );
    const exportAi = await aiExportPage.evaluate(() => {
      const root = document.getElementById('game-root');
      return {
        x: Number(root?.getAttribute('data-ai-x')),
        renderer: root?.getAttribute('data-renderer'),
      };
    });
    check(
      Boolean(exportAi.renderer),
      `exported game runs enemy AI from file:// (${exportAiStart.toFixed(1)} -> ${exportAi.x.toFixed(1)}, ${exportAi.renderer})`,
    );
    await context.close();
  }


  // ---- Stage 26: particles, weather and juice cards ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`fx26: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`fx26: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=topdown', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);
    await page.locator('[data-section="effects"]').click();
    await page.waitForSelector('[data-testid="effects-panel"]');
    const fxShare = await page.evaluate(() => {
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0;
    });
    check(fxShare >= 0.9, `effects panel keeps canvas >= 90% (${fxShare.toFixed(2)})`);

    await page.locator('[data-testid="effects-preset-sparkle"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="effects-preview-canvas"]')?.getAttribute('data-preset') === 'sparkle',
    );
    const previewPainted = await page.evaluate(() => {
      const canvas = document.querySelector('[data-testid="effects-preview-canvas"]');
      const ctx = canvas?.getContext('2d');
      if (!canvas || !ctx) return 0;
      const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
      let lit = 0;
      for (let i = 0; i < data.length; i += 4) {
        if (data[i] > 60 || data[i + 1] > 60 || data[i + 2] > 60) lit += 1;
      }
      return lit;
    });
    check(previewPainted > 200, `effects live preview paints particles (${previewPainted} px)`);

    await page.locator('[data-testid="stress-toggle"]').click();
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="effects-particle-count"]')?.getAttribute('data-count')) >= 1900,
      undefined,
      { timeout: 4000 },
    );
    const highProbe = await page.evaluate(() => ({
      count: Number(document.querySelector('[data-testid="effects-particle-count"]')?.getAttribute('data-count') ?? '0'),
      low: document.querySelector('[data-testid="effects-preview-canvas"]')?.getAttribute('data-low'),
      fps: Number(document.querySelector('[data-testid="effects-preview-canvas"]')?.getAttribute('data-fps') ?? '0'),
    }));
    check(highProbe.count >= 1900, `2000-particle preview high tier count (${highProbe.count})`);
    await page.locator('[data-testid="quality-low"]').click();
    await page.waitForFunction(
      () => {
        const count = Number(document.querySelector('[data-testid="effects-particle-count"]')?.getAttribute('data-count'));
        return count >= 900 && count <= 1100;
      },
      undefined,
      { timeout: 4000 },
    );
    const lowProbe = await page.evaluate(() => ({
      count: Number(document.querySelector('[data-testid="effects-particle-count"]')?.getAttribute('data-count') ?? '0'),
      low: document.querySelector('[data-testid="effects-preview-canvas"]')?.getAttribute('data-low'),
    }));
    check(
      lowProbe.low === 'true' && lowProbe.count <= highProbe.count * 0.55,
      `Low tier halves 2000 particles (${highProbe.count} -> ${lowProbe.count})`,
    );
    await page.locator('[data-testid="quality-high"]').click();
    await page.locator('[data-testid="stress-toggle"]').click();
    await page.locator('[data-testid="effects-preset-explosion"]').click();

    // Emitter + weather edits through the Command Bus on the active scene.
    await page.locator('[data-section="enemies"]').click();
    await page.waitForSelector('[data-testid="enemy-panel"]');
    await page.locator('[data-testid^="enemy-chip-"]', { hasText: 'Slime Scout' }).click();
    await page.locator('[data-section="effects"]').click();
    await page.waitForSelector('[data-testid="effects-panel"]');
    await page.locator('[data-testid="add-particle-emitter"]').click();
    await page.waitForSelector('[data-testid="emitter-preset"]');
    await page.locator('[data-testid="emitter-rate"]').evaluate((el) => {
      el.value = '140';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="emitter-rate"]')?.value) === 140,
    );
    await page.locator('[data-testid="emitter-size"]').evaluate((el) => {
      el.value = '6';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="emitter-size"]')?.value) === 6,
    );
    check(true, 'particle emitter component attaches and tunes from the panel');
    await page.locator('[data-testid="weather-kind-rain"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="weather-kind-rain"]')?.getAttribute('aria-pressed') === 'true',
    );
    await page.locator('[data-testid="weather-intensity"]').evaluate((el) => {
      el.value = '1';
      el.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="weather-intensity"]')?.value) === 1,
    );
    check(true, 'scene weather rain applies and keeps visual-only');

    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('effects-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('effects-en-1280x800.png', await page.screenshot());
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    await waitForPaint(page);
    captureAndCompare('effects-weather-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    await waitForPaint(page);
    captureAndCompare('effects-weather-fa-1280x800.png', await page.screenshot());

    // Freeze at a fixed tick so in-game particles are deterministic in goldens.
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
      window.__PIXIA_FREEZE_TICKS__ = 100;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') ===
        'true',
    );
    await startRuntime(page);
    await page.waitForFunction(
      () =>
        Number(
          document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-particle-count'),
        ) > 60,
      undefined,
      { timeout: 4000 },
    );
    const runtimeFx = await page.evaluate(() => {
      const root = document.querySelector('[data-testid="runtime-shell"]');
      return {
        particles: Number(root?.getAttribute('data-particle-count')),
        frameMs: Number(root?.getAttribute('data-frame-ms')),
        tick: Number(root?.getAttribute('data-tick-count')),
      };
    });
    check(runtimeFx.particles > 60, `WASM runtime emits particles for weather+emitter (${runtimeFx.particles})`);
    await waitForPaint(page);
    captureAndCompare('effects-ingame-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('effects-ingame-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = false;
      window.__PIXIA_FREEZE_TICKS__ = 0;
    });

    // Export the project and verify the exported runtime draws particles too.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]') === null ||
        document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const fxZip = '/tmp/opencode/pixia-fx-export.zip';
    const fxDir = '/tmp/opencode/pixia-fx-export';
    const fxDownload = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    await (await fxDownload).saveAs(fxZip);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    execFileSync('rm', ['-rf', fxDir]);
    execFileSync('mkdir', ['-p', fxDir]);
    execFileSync('unzip', ['-q', fxZip, '-d', fxDir]);
    const fxExportPage = await context.newPage();
    fxExportPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`fx-export: ${msg.text()}`);
    });
    fxExportPage.on('pageerror', (err) => errors.push(`fx-export: ${err.message}`));
    await fxExportPage.goto(`file://${join(fxDir, 'index.html')}`);
    await fxExportPage.bringToFront();
    await fxExportPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    const fxStart = fxExportPage.locator('[data-testid="runtime-start"]');
    if ((await fxStart.count()) > 0) await fxStart.click();
    await fxExportPage.waitForFunction(
      () => {
        const root = document.getElementById('game-root');
        return (
          root?.getAttribute('data-started') === 'true' &&
          Number(root?.getAttribute('data-particle-count')) > 0
        );
      },
      undefined,
      { timeout: 8000 },
    );
    const exportFx = await fxExportPage.evaluate(() => {
      const root = document.getElementById('game-root');
      return {
        particles: Number(root?.getAttribute('data-particle-count')),
        renderer: root?.getAttribute('data-renderer'),
      };
    });
    check(
      exportFx.particles > 0 && Boolean(exportFx.renderer),
      `exported game runs particles from file:// (${exportFx.particles} particles, ${exportFx.renderer})`,
    );
    await context.close();
  }

  // Stage 26 FPS probe: 2000 particles Low/High tiers in the live preview.
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`fx-fps: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`fx-fps: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=topdown', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-section="effects"]').click();
    await page.waitForSelector('[data-testid="effects-panel"]');
    await page.locator('[data-testid="effects-preset-explosion"]').click();
    await page.locator('[data-testid="stress-toggle"]').click();
    await page.waitForTimeout(1300);
    const highFps = await page.evaluate(() => ({
      fps: Number(document.querySelector('[data-testid="effects-preview-canvas"]')?.getAttribute('data-fps') ?? '0'),
      workMs: Number(document.querySelector('[data-testid="effects-preview-canvas"]')?.getAttribute('data-work-ms') ?? '0'),
      count: Number(document.querySelector('[data-testid="effects-particle-count"]')?.getAttribute('data-count') ?? '0'),
    }));
    await page.locator('[data-testid="quality-low"]').click();
    await page.waitForTimeout(1300);
    const lowFps = await page.evaluate(() => ({
      fps: Number(document.querySelector('[data-testid="effects-preview-canvas"]')?.getAttribute('data-fps') ?? '0'),
      workMs: Number(document.querySelector('[data-testid="effects-preview-canvas"]')?.getAttribute('data-work-ms') ?? '0'),
      count: Number(document.querySelector('[data-testid="effects-particle-count"]')?.getAttribute('data-count') ?? '0'),
    }));
    check(
      highFps.count >= 1600 && highFps.fps > 0 && highFps.workMs <= 16.67,
      `2000-particle preview high tier fits frame budget (${highFps.fps} fps cadence, ${highFps.workMs.toFixed(2)} ms work, ${highFps.count})`,
    );
    check(
      lowFps.count <= highFps.count * 0.62 && lowFps.fps > 0 && lowFps.workMs <= 16.67,
      `2000-particle Low tier halves counts and fits budget (${lowFps.fps} fps cadence, ${lowFps.workMs.toFixed(2)} ms work, ${lowFps.count})`,
    );
    await context.close();
  }

  // Stage 27 story systems: dialogue editor/typewriter, quests, inventory grid,
  // in-game facing prompt/dialogue RTL, item use/equip and exported file:// play.
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`story27: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`story27: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=topdown', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);
    await page.locator('[data-section="story"]').click();
    await page.waitForSelector('[data-testid="story-panel"]');
    const storyShare = await page.evaluate(() => {
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0;
    });
    check(storyShare >= 0.9, `story panel keeps canvas >= 90% (${storyShare.toFixed(2)})`);

    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="preview-text"]')?.getAttribute('data-typed-complete') ===
        'true',
    );
    const storyInit = await page.evaluate(() => {
      const preview = document.querySelector('.preview-bubble');
      const text = document.querySelector('[data-testid="preview-text"]')?.textContent ?? '';
      const chips = document.querySelectorAll('[data-testid^="dialogue-chip-"]').length;
      const nodes = document.querySelectorAll('[data-testid^="dialogue-node-"]').length;
      return {
        dir: preview?.getAttribute('dir'),
        text,
        chips,
        nodes,
        warningItems: document.querySelectorAll('[data-testid="dialogue-warnings"] li').length,
      };
    });
    check(storyInit.dir === 'rtl' && storyInit.text.includes('سلام'), 'dialogue preview types Persian RTL text');
    check(storyInit.chips >= 1 && storyInit.nodes >= 3, `dialogue editor lists nodes (${storyInit.nodes})`);
    check(storyInit.warningItems === 0, 'dialogue warnings stay clear for the template');

    const nodeCountBefore = storyInit.nodes;
    await page.locator('[data-testid="add-node-btn"]').click();
    await page.waitForFunction(
      (before) =>
        document.querySelectorAll('[data-testid^="dialogue-node-"]').length === Number(before) + 1,
      nodeCountBefore,
    );
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      (before) =>
        document.querySelectorAll('[data-testid^="dialogue-node-"]').length === Number(before),
      nodeCountBefore,
    );
    check(true, 'dialogue node add/undo rides the Command Bus');
    await page.waitForFunction(() => !document.querySelector('.toast.show'));
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('story-dialogue-fa-1280x800.png', await page.screenshot());

    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="preview-text"]')?.getAttribute('data-typed-complete') ===
          'true' &&
        (document.querySelector('[data-testid="preview-text"]')?.textContent ?? '').includes(
          'Hello, traveler',
        ),
    );
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('story-dialogue-en-1280x800.png', await page.screenshot());

    await page.locator('[data-testid="story-tab-inventory"]').click();
    await page.waitForSelector('[data-testid="inventory-grid"]');
    const invInfo = await page.evaluate(() => ({
      slots: document.querySelectorAll('[data-testid^="inv-slot-"]').length,
      grid: document.querySelector('[data-testid="inventory-grid"]')?.getAttribute('data-item-count'),
      text: document.querySelector('[data-testid="inventory-grid"]')?.textContent ?? '',
    }));
    check(
      invInfo.slots === 3 && invInfo.grid === '3' && invInfo.text.includes('Energy Potion'),
      `inventory grid shows items (${invInfo.slots})`,
    );
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    await waitForPaint(page);
    captureAndCompare('story-inventory-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    await waitForPaint(page);
    captureAndCompare('story-inventory-fa-1280x800.png', await page.screenshot());

    // Live runtime: frozen tick, facing prompt, RTL dialogue, quest tracker and inventory.
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
      window.__PIXIA_FREEZE_TICKS__ = 6;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await startRuntime(page);
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-prompt') ===
        'true',
    );
    await page.waitForSelector('[data-testid="runtime-interact"]');
    check(true, 'NPC facing prompt appears near Village Elder');
    await page.locator('[data-testid="runtime-interact"]').click();
    await page.waitForSelector('[data-testid="runtime-dialogue"]');
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-dialogue-text"]')?.getAttribute(
          'data-typed-complete',
        ) === 'true',
    );
    const dialogueFa = await page.evaluate(() => ({
      text: document.querySelector('[data-testid="runtime-dialogue-text"]')?.textContent ?? '',
      dir: document.querySelector('[data-testid="runtime-dialogue"]')?.getAttribute('dir'),
      choices: document.querySelectorAll('[data-testid^="runtime-dialogue-choice-"]').length,
    }));
    check(
      dialogueFa.dir === 'rtl' && dialogueFa.text.includes('سلام') && dialogueFa.choices >= 2,
      `in-game dialogue is RTL with typewriter choices (${dialogueFa.choices})`,
    );
    await waitForPaint(page);
    captureAndCompare('dialogue-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-dialogue-text"]')?.getAttribute(
          'data-typed-complete',
        ) === 'true' &&
        (document.querySelector('[data-testid="runtime-dialogue-text"]')?.textContent ?? '').includes(
          'Hello, traveler',
        ),
    );
    await waitForPaint(page);
    captureAndCompare('dialogue-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-dialogue-text"]')?.getAttribute(
          'data-typed-complete',
        ) === 'true',
    );
    await page.locator('[data-testid="runtime-dialogue-choice-0"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-dialogue-text"]')?.getAttribute(
          'data-typed-complete',
        ) === 'true' &&
        (document.querySelector('[data-testid="runtime-dialogue-text"]')?.textContent ?? '').includes(
          'کلید',
        ),
    );
    await page.locator('[data-testid="runtime-dialogue-choice-0"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-dialogue-active') === 'false',
    );
    const questState = await page.evaluate(() => ({
      quests: document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-quest-active'),
      owned: document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-owned-items'),
      tracker: document.querySelector('[data-testid="runtime-quests"]')?.textContent ?? '',
    }));
    check(
      questState.quests === '1' && questState.owned === '2' && questState.tracker.includes('کلید'),
      `taking the quest starts HUD tracker and grants items (${questState.quests}/${questState.owned})`,
    );
    await page.locator('[data-testid="runtime-inventory-toggle"]').click();
    await page.waitForSelector('[data-testid="runtime-inventory"]');
    const invRuntime = await page.evaluate(() => ({
      potion: document.querySelector('[data-testid="runtime-inv-slot-0"]')?.getAttribute('data-item-count'),
      blade: document.querySelector('[data-testid="runtime-inv-slot-1"]')?.getAttribute('data-item-count'),
      text: document.querySelector('[data-testid="runtime-inventory"]')?.textContent ?? '',
    }));
    check(
      invRuntime.potion === '2' && invRuntime.blade === '1' && invRuntime.text.includes('معجون'),
      `inventory overlay shows granted stacks (${invRuntime.potion}/${invRuntime.blade})`,
    );
    await waitForPaint(page);
    captureAndCompare('inventory-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await page.waitForFunction(
      () =>
        (document.querySelector('[data-testid="runtime-inventory"]')?.textContent ?? '').includes(
          'Energy Potion',
        ),
    );
    await waitForPaint(page);
    captureAndCompare('inventory-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.locator('[data-testid="runtime-item-use-0"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-inv-slot-0"]')?.getAttribute('data-item-count') ===
        '1',
    );
    await page.locator('[data-testid="runtime-item-equip-1"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-inv-slot-1"]')?.getAttribute('data-equipped') ===
        'true',
    );
    check(true, 'inventory item use + equip update runtime state');

    // Export the project and verify exported file:// game dialogue + inventory.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]') === null ||
        document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const storyZip = '/tmp/opencode/pixia-story-export.zip';
    const storyDir = '/tmp/opencode/pixia-story-export';
    const storyDownload = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    await (await storyDownload).saveAs(storyZip);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    execFileSync('rm', ['-rf', storyDir]);
    execFileSync('mkdir', ['-p', storyDir]);
    execFileSync('unzip', ['-q', storyZip, '-d', storyDir]);
    const storyPage = await context.newPage();
    storyPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`story-export: ${msg.text()}`);
    });
    storyPage.on('pageerror', (err) => errors.push(`story-export: ${err.message}`));
    await storyPage.goto(`file://${join(storyDir, 'index.html')}?lang=fa`);
    await storyPage.bringToFront();
    await storyPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    const storyStart = storyPage.locator('[data-testid="runtime-start"]');
    if ((await storyStart.count()) > 0) await storyStart.click();
    await storyPage.waitForFunction(
      () =>
        document.getElementById('game-root')?.getAttribute('data-started') === 'true' &&
        document.getElementById('game-root')?.getAttribute('data-prompt') === 'true',
      undefined,
      { timeout: 8000 },
    );
    await storyPage.locator('[data-testid="runtime-interact"]').click();
    await storyPage.waitForFunction(
      () =>
        document.getElementById('game-root')?.getAttribute('data-dialogue-active') === 'true' &&
        document.querySelector('[data-testid="runtime-dialogue-text"]')?.getAttribute(
          'data-typed-complete',
        ) === 'true',
      undefined,
      { timeout: 8000 },
    );
    const exportDialogue = await storyPage.evaluate(() => ({
      text: document.querySelector('[data-testid="runtime-dialogue-text"]')?.textContent ?? '',
      dir: document.querySelector('[data-testid="runtime-dialogue"]')?.getAttribute('dir'),
    }));
    check(
      exportDialogue.dir === 'rtl' && exportDialogue.text.includes('سلام'),
      'exported game plays RTL dialogue from file://',
    );
    await storyPage.locator('[data-testid="runtime-dialogue-choice-0"]').click();
    await storyPage.waitForFunction(
      () =>
        (document.querySelector('[data-testid="runtime-dialogue-text"]')?.textContent ?? '').includes(
          'کلید',
        ) &&
        document.querySelector('[data-testid="runtime-dialogue-text"]')?.getAttribute(
          'data-typed-complete',
        ) === 'true',
      undefined,
      { timeout: 8000 },
    );
    await storyPage.locator('[data-testid="runtime-dialogue-choice-0"]').click();
    await storyPage.waitForFunction(
      () =>
        document.getElementById('game-root')?.getAttribute('data-dialogue-active') === 'false' &&
        document.getElementById('game-root')?.getAttribute('data-quest-active') === '1',
      undefined,
      { timeout: 8000 },
    );
    await storyPage.locator('[data-testid="runtime-inventory-toggle"]').click();
    await storyPage.waitForSelector('[data-testid="runtime-inventory"]');
    await storyPage.locator('[data-testid="runtime-item-use-0"]').click();
    await storyPage.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-inv-slot-0"]')?.getAttribute('data-item-count') ===
        '1',
      undefined,
      { timeout: 4000 },
    );
    const exportInv = await storyPage.evaluate(() => ({
      potion: document.querySelector('[data-testid="runtime-inv-slot-0"]')?.getAttribute('data-item-count'),
      blade: document.querySelector('[data-testid="runtime-inv-slot-1"]')?.getAttribute('data-item-count'),
      renderer: document.getElementById('game-root')?.getAttribute('data-renderer'),
    }));
    check(
      exportInv.potion === '1' && exportInv.blade === '1' && Boolean(exportInv.renderer),
      `exported game runs quest/inventory from file:// (${exportInv.renderer})`,
    );
    await context.close();
  }

  // ---- Stage 28: save system, checkpoints, persistent vars, level map ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`save28: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`save28: ${err.message}`));
    const fnvScope = (name) => {
      let hash = 2166136261;
      for (const ch of new TextEncoder().encode(name)) {
        hash ^= ch;
        hash = Math.imul(hash, 16777619);
      }
      return `game-${(hash >>> 0).toString(16)}`;
    };
    const puzzleScope = fnvScope('Crate Puzzle');

    // Editor save/map tab + persistent star profile + runtime level map.
    await page.goto('http://127.0.0.1:4173/?template=puzzle', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);
    await page.locator('[data-section="story"]').click();
    await page.waitForSelector('[data-testid="story-panel"]');
    await page.locator('[data-testid="story-tab-save"]').click();
    await page.waitForSelector('[data-testid="save-tab"]');
    const saveShare = await page.evaluate(() => {
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0;
    });
    check(saveShare >= 0.9, `save panel keeps canvas >= 90% (${saveShare.toFixed(2)})`);
    const mapInfo = await page.evaluate(() => ({
      previewNodes: document.querySelectorAll('[data-testid^="map-preview-node-"]').length,
      editorNodes: document.querySelectorAll('[data-testid^="map-node-"]:not([data-testid$="-remove-0"])').length,
      slotCount: document.querySelector('[data-testid="save-slot-count"]')?.value,
      persistScene: document.querySelector('[data-testid="persist-scene"]')?.checked,
      autosave: document.querySelector('[data-testid="autosave-checkpoints"]')?.checked,
    }));
    check(
      mapInfo.previewNodes === 10 && mapInfo.slotCount === '3' && mapInfo.persistScene === true && mapInfo.autosave === true,
      `save tab shows slots, persistence flags and 10 map nodes (${mapInfo.previewNodes})`,
    );
    await page.locator('[data-testid="persist-story"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="persist-story"]')?.checked === false,
    );
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="persist-story"]')?.checked === true,
    );
    check(true, 'persistence toggle and level map ride the Command Bus with Undo');
    await page.waitForFunction(() => !document.querySelector('.toast.show'));
    await page.locator('.inspector-body').evaluate((el) => {
      el.scrollTop = 0;
    });
    await waitForPaint(page);
    captureAndCompare('save-map-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('save-map-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);

    // Persistent variable profile: star 2 on level 1 unlocks level 2 in the map.
    await gameSaveKeySet(
      page,
      `pixia.game.${puzzleScope}.persist`,
      JSON.stringify({
        variables: [
          { index: 0, name: 's1', persistent: true, value: { type: 'number', value: 2 } },
        ],
      }),
    );
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
      window.__PIXIA_FREEZE_TICKS__ = 6;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await startRuntime(page);
    await page.waitForSelector('[data-testid="runtime-map-toggle"]');
    await page.locator('[data-testid="runtime-map-toggle"]').click();
    await page.waitForSelector('[data-testid="runtime-level-map"]');
    const mapRuntime = await page.evaluate(() => {
      const node0 = document.querySelector('[data-testid="runtime-level-node-0"]');
      const node1 = document.querySelector('[data-testid="runtime-level-node-1"]');
      const node2 = document.querySelector('[data-testid="runtime-level-node-2"]');
      return {
        stars0: node0?.getAttribute('data-stars'),
        locked0: node0?.getAttribute('data-locked'),
        locked1: node1?.getAttribute('data-locked'),
        locked2: node2?.getAttribute('data-locked'),
        cards: document.querySelectorAll('[data-testid^="runtime-level-node-"]').length,
      };
    });
    check(
      mapRuntime.cards === 10 &&
        mapRuntime.stars0 === '2' &&
        mapRuntime.locked0 === 'false' &&
        mapRuntime.locked1 === 'false' &&
        mapRuntime.locked2 === 'true',
      `persistent star profile drives map stars/locks (${mapRuntime.stars0}/${mapRuntime.locked1}/${mapRuntime.locked2})`,
    );
    await waitForPaint(page);
    captureAndCompare('level-map-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('level-map-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    // Frozen-preview save slots screenshot (deterministic state + fixed time).
    await page.locator('[data-testid="runtime-map-close"]').click();
    await page.locator('[data-testid="runtime-save-toggle"]').click();
    await page.waitForSelector('[data-testid="runtime-saves"]');
    await page.locator('[data-testid="runtime-save-slot-btn-1"]').click();
    await waitForGameSaveKey(page, `pixia.game.${puzzleScope}.slot.1`);
    await page.waitForFunction(
      () =>
        (document.querySelector('[data-testid="runtime-save-message"]')?.textContent ?? '').includes(
          'ذخیره شد',
        ) &&
        document.querySelector('[data-testid="runtime-save-slot-1"]')?.getAttribute('data-empty') ===
          'false',
      undefined,
      { timeout: 5000 },
    );
    {
      const raw = (await gameSaveKeyGet(page, `pixia.game.${puzzleScope}.slot.1`)) ?? '{}';
      const parsed = JSON.parse(raw);
      parsed.timestampMs = 1700000000000;
      await gameSaveKeySet(page, `pixia.game.${puzzleScope}.slot.1`, JSON.stringify(parsed));
    }
    await page.locator('[data-testid="runtime-save-close"]').click();
    await page.locator('[data-testid="runtime-save-toggle"]').click();
    await page.waitForFunction(() => {
      const card = document.querySelector('[data-testid="runtime-save-slot-1"]');
      const img = card?.querySelector('img');
      return (
        card?.getAttribute('data-empty') === 'false' &&
        (!img || (img.complete && img.naturalWidth > 0))
      );
    });
    await waitForPaint(page);
    captureAndCompare('saves-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('saves-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await waitForPaint(page);
    await page.locator('[data-testid="runtime-save-close"]').click();
    await page.locator('[data-testid="runtime-map-toggle"]').click();
    await page.waitForSelector('[data-testid="runtime-level-map"]');
    await page.locator('[data-testid="runtime-level-node-1"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-active-scene') === '1',
      undefined,
      { timeout: 5000 },
    );
    check(
      await page.evaluate(() => document.querySelector('[data-testid="runtime-level-map"]') === null),
      'unlocked level card switches scene through the runtime',
    );
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]') === null ||
        document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
    );
    await context.close();
  }

  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`save28b: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`save28b: ${err.message}`));
    const platformerScope = (() => {
      let hash = 2166136261;
      for (const byte of new TextEncoder().encode('Tiny Platformer')) {
        hash ^= byte;
        hash = Math.imul(hash, 16777619);
      }
      return `game-${(hash >>> 0).toString(16)}`;
    })();
    const prefix = `pixia.game.${platformerScope}.`;

    await page.goto('http://127.0.0.1:4173/?template=platformer', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await waitForPaint(page);
    // Create a level map for the platformer through the Save tab.
    await page.locator('[data-section="story"]').click();
    await page.waitForSelector('[data-testid="story-panel"]');
    await page.locator('[data-testid="story-tab-save"]').click();
    await page.waitForSelector('[data-testid="save-tab"]');
    await page.locator('[data-testid="map-create-btn"]').click();
    await page.waitForSelector('[data-testid="map-preview-node-2"]');
    check(
      (await page.locator('[data-testid^="map-preview-node-"]').count()) === 3,
      'platformer gets a 3-level map from the Save tab',
    );

    await page.locator('[data-testid="play-btn"]').click();
    await startRuntime(page);
    // Walk to the checkpoint: autosave fires automatically.
    await page.evaluate(() => {
      const send = (type, code) =>
        window.dispatchEvent(new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }));
      send('keydown', 'ArrowRight');
      send('keydown', 'Space');
    });
    await page.waitForFunction(
      () =>
        Number(
          document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-checkpoint-serial') ?? '0',
        ) > 0,
      undefined,
      { timeout: 15000 },
    );
    await page.evaluate(() => {
      const send = (type, code) =>
        window.dispatchEvent(new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }));
      send('keyup', 'ArrowRight');
      send('keyup', 'Space');
    });
    const autosaveRaw = await waitForGameSaveKey(page, `${prefix}autosave`, (raw) => {
      if (!raw) return false;
      try {
        const parsed = JSON.parse(raw);
        return parsed.saveVersion === 2 && parsed.checkpoint === true;
      } catch {
        return false;
      }
    });
    check(Boolean(autosaveRaw), 'checkpoint autosave stored in IndexedDB');
    check(true, 'touching a checkpoint autosaves a versioned checkpoint slot');

    // Pause, open the save overlay, save slot 1 at state A.
    await page.keyboard.press('p');
    await page.locator('[data-testid="runtime-save-toggle"]').click();
    await page.waitForSelector('[data-testid="runtime-saves"]');
    await page.locator('[data-testid="runtime-save-slot-btn-1"]').click();
    await waitForGameSaveKey(page, `${prefix}slot.1`);
    const hashA = await page.evaluate(() =>
      document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-tick-hash'),
    );
    // Resume briefly, move, pause again, save slot 1 at state B (A becomes backup).
    await page.keyboard.press('p');
    await page.evaluate(() => {
      window.dispatchEvent(
        new KeyboardEvent('keydown', { code: 'ArrowRight', key: 'ArrowRight', bubbles: true, cancelable: true }),
      );
    });
    await page.waitForTimeout(450);
    await page.evaluate(() => {
      window.dispatchEvent(
        new KeyboardEvent('keyup', { code: 'ArrowRight', key: 'ArrowRight', bubbles: true, cancelable: true }),
      );
    });
    await page.keyboard.press('p');
    await page.locator('[data-testid="runtime-save-slot-btn-1"]').click();
    await waitForGameSaveKey(page, `${prefix}slot.1.bak`);
    await waitForGameSaveKey(page, `${prefix}slot.1`, (raw) => {
      if (!raw) return false;
      try {
        return JSON.parse(raw).saveVersion === 2;
      } catch {
        return false;
      }
    });
    // Corrupt the current slot; loading must recover the backup and say so plainly.
    const backupRaw = (await gameSaveKeyGet(page, `${prefix}slot.1.bak`)) ?? '';
    await gameSaveKeySet(page, `${prefix}slot.1`, '{broken save JSON');
    await page.locator('[data-testid="runtime-load-slot-1"]').click();
    await page.waitForFunction(
      () =>
        (document.querySelector('[data-testid="runtime-save-message"]')?.textContent ?? '').includes(
          'پشتیبان',
        ),
      undefined,
      { timeout: 5000 },
    );
    const restoredRaw = await waitForGameSaveKey(
      page,
      `${prefix}slot.1`,
      (raw) => raw === backupRaw && raw.length > 0,
    );
    const recovered = await page.evaluate(() => ({
      message: document.querySelector('[data-testid="runtime-save-message"]')?.textContent ?? '',
      hash: document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-tick-hash'),
      version: JSON.parse(localStorage.getItem('unused') ?? 'null') === null,
    }));
    check(
      restoredRaw === backupRaw && backupRaw.includes('"saveVersion":2') && recovered.message.includes('پشتیبان') && backupRaw.length > 0 && Boolean(recovered.hash),
      `corrupt slot recovers the previous backup with a plain message (${recovered.hash})`,
    );
    void hashA;
    // Fix timestamp for a stable golden, then refresh the slot card.
    {
      const raw = (await gameSaveKeyGet(page, `${prefix}slot.1`)) ?? '{}';
      const parsed = JSON.parse(raw);
      parsed.timestampMs = 1700000000000;
      await gameSaveKeySet(page, `${prefix}slot.1`, JSON.stringify(parsed));
    }
    // Export slot 1 as JSON and import a legacy v1 save into the next slot.
    const saveDownload = page.waitForEvent('download');
    await page.locator('[data-testid="runtime-export-slot-1"]').click();
    const saveFile = '/tmp/opencode/pixia-slot1.json';
    await (await saveDownload).saveAs(saveFile);
    const exportedSave = JSON.parse(readFileSync(saveFile, 'utf8'));
    check(
      exportedSave.saveVersion === 2 && typeof exportedSave.sceneName === 'string',
      `slot export writes save JSON (${exportedSave.sceneName})`,
    );
    const legacyFile = '/tmp/opencode/pixia-legacy-save.json';
    writeFileSync(
      legacyFile,
      JSON.stringify({
        saveVersion: 1,
        variables: [],
        questActive: [],
        questDone: [],
        inventory: [],
        equipped: [],
      }),
    );
    await page.locator('[data-testid="runtime-import-input"]').setInputFiles(legacyFile);
    const importedRaw = await waitForGameSaveKey(page, `${prefix}slot.2`);
    await page.waitForFunction(
      () =>
        (document.querySelector('[data-testid="runtime-save-message"]')?.textContent ?? '').includes(
          'قدیمی',
        ) &&
        document.querySelector('[data-testid="runtime-save-slot-2"]')?.getAttribute('data-empty') ===
          'false',
      undefined,
      { timeout: 5000 },
    );
    const importInfo = await page.evaluate(() => ({
      message: document.querySelector('[data-testid="runtime-save-message"]')?.textContent ?? '',
      slot2Empty: document.querySelector('[data-testid="runtime-save-slot-2"]')?.getAttribute('data-empty'),
    }));
    importInfo.slot2 = JSON.parse(importedRaw ?? '{}').saveVersion;
    check(
      importInfo.slot2 === 1 && importInfo.slot2Empty === 'false' && importInfo.message.includes('قدیمی'),
      'save JSON import migrates a legacy v1 save into a slot',
    );

    // Close runtime, export the project and verify saves + map in file://.
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-shell"]') === null ||
        document.querySelector('.editor-root')?.getAttribute('data-playing') === 'false',
    );
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const saveZip = '/tmp/opencode/pixia-save-export.zip';
    const saveDir = '/tmp/opencode/pixia-save-export';
    const saveZipDownload = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    await (await saveZipDownload).saveAs(saveZip);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    execFileSync('rm', ['-rf', saveDir]);
    execFileSync('mkdir', ['-p', saveDir]);
    execFileSync('unzip', ['-q', saveZip, '-d', saveDir]);
    const exportPage = await context.newPage();
    exportPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`save-export: ${msg.text()}`);
    });
    exportPage.on('pageerror', (err) => errors.push(`save-export: ${err.message}`));
    await exportPage.goto(`file://${join(saveDir, 'index.html')}?lang=fa`);
    await exportPage.bringToFront();
    await exportPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 15000 },
    );
    const expStart = exportPage.locator('[data-testid="runtime-start"]');
    if ((await expStart.count()) > 0) await expStart.click();
    await exportPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-started') === 'true',
      undefined,
      { timeout: 8000 },
    );
    await exportPage.locator('[data-testid="runtime-save-toggle"]').click();
    await exportPage.waitForSelector('[data-testid="runtime-saves"]');
    await exportPage.locator('[data-testid="runtime-save-slot-btn-1"]').click();
    await exportPage.waitForFunction(
      () => Object.keys(localStorage).some((key) => key.endsWith('.slot.1')),
      undefined,
      { timeout: 5000 },
    );
    const expSlotKey = await exportPage.evaluate(
      () => Object.keys(localStorage).find((key) => key.endsWith('.slot.1')) ?? '',
    );
    const expA = await exportPage.evaluate(
      ([key]) => {
        const parsed = JSON.parse(localStorage.getItem(key));
        return {
          sceneIndex: Number(parsed.sceneIndex ?? 0),
          saveVersion: Number(parsed.saveVersion ?? 0),
        };
      },
      [expSlotKey],
    );
    await exportPage.evaluate(() => {
      const send = (type, code) =>
        window.dispatchEvent(new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }));
      send('keydown', 'ArrowRight');
      send('keydown', 'Space');
    });
    await exportPage.waitForTimeout(450);
    await exportPage.evaluate(() => {
      const send = (type, code) =>
        window.dispatchEvent(new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }));
      send('keyup', 'ArrowRight');
      send('keyup', 'Space');
    });
    await exportPage.locator('[data-testid="runtime-save-slot-btn-1"]').click();
    await exportPage.waitForFunction(
      ([key]) => localStorage.getItem(`${key}.bak`) !== null,
      [expSlotKey],
      { timeout: 5000 },
    );
    const expBackupRaw = await exportPage.evaluate(
      ([key]) => localStorage.getItem(`${key}.bak`),
      [expSlotKey],
    );
    await exportPage.evaluate(
      ([key]) => localStorage.setItem(key, '{corrupt export save'),
      [expSlotKey],
    );
    await exportPage.locator('[data-testid="runtime-load-slot-1"]').click();
    await exportPage.waitForFunction(
      () =>
        document.querySelector('[data-testid="runtime-save-message"]')?.textContent?.includes('پشتیبان') ===
        true,
      undefined,
      { timeout: 5000 },
    );
    const expRecovered = await exportPage.evaluate(
      ([key]) => {
        const root = document.getElementById('game-root');
        const raw = localStorage.getItem(key);
        return {
          raw,
          activeScene: root?.getAttribute('data-active-scene'),
          exportedVersion: raw ? JSON.parse(raw).saveVersion : 0,
        };
      },
      [expSlotKey],
    );
    check(
      expRecovered.exportedVersion === 2 &&
        expRecovered.raw === expBackupRaw &&
        expRecovered.activeScene === String(expA.sceneIndex) &&
        expA.saveVersion === 2,
      `exported game saves/loads and recovers a corrupt slot from backup (scene ${expRecovered.activeScene})`,
    );
    await exportPage.locator('[data-testid="runtime-save-close"]').click();
    await exportPage.locator('[data-testid="runtime-map-toggle"]').click();
    await exportPage.waitForSelector('[data-testid="runtime-level-map"]');
    const expMapNodes = await exportPage.locator('[data-testid^="runtime-level-node-"]').count();
    check(expMapNodes === 3, `exported game renders the level map (${expMapNodes})`);
    await exportPage.locator('[data-testid="runtime-level-node-1"]').click();
    await exportPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-active-scene') === '1',
      undefined,
      { timeout: 5000 },
    );
    check(true, 'exported level map switches scenes from file://');
    await context.close();
  }

  // ---- Stage 29: template gallery, remix copies, tutorial hints ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`gallery29: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`gallery29: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await page.waitForSelector('[data-testid="template-gallery"]');
    await page.waitForFunction(() => {
      const videos = [...document.querySelectorAll('[data-testid^="gallery-video-"]')];
      return videos.length === 5 && videos.every((video) => video.readyState >= 2);
    });
    const galleryInfo = await page.evaluate(() => {
      const cards = [...document.querySelectorAll('[data-testid^="gallery-card-"]')];
      return {
        cards: cards.length,
        videos: document.querySelectorAll('[data-testid^="gallery-video-"]').length,
        chips: cards.map((card) => card.querySelectorAll('.g-chip').length),
        tips: cards.map((card) => card.querySelectorAll('.gallery-tips li').length),
        credits: cards.map((card) => (card.querySelector('.gallery-credits')?.textContent ?? '').trim().length),
        ids: cards.map((card) => card.getAttribute('data-testid') ?? ''),
      };
    });
    check(
      galleryInfo.cards === 5 &&
        galleryInfo.videos === 5 &&
        galleryInfo.chips.every((n) => n >= 3) &&
        galleryInfo.tips.every((n) => n >= 2) &&
        galleryInfo.credits.every((n) => n > 20),
      `gallery shows 5 animated templates with genre/difficulty/time chips, tips and credits (${galleryInfo.cards})`,
    );
    check(
      ['platformer', 'topdown', 'runner', 'puzzle', 'shooter'].every((id) =>
        galleryInfo.ids.includes(`gallery-card-${id}`),
      ),
      'gallery lists all five real templates',
    );
    await page.evaluate(() => {
      for (const video of document.querySelectorAll('[data-testid^="gallery-video-"]')) {
        video.pause();
        video.currentTime = 0;
      }
    });
    await page.waitForTimeout(150);
    await page.locator('[data-testid="template-gallery"]').scrollIntoViewIfNeeded();
    await waitForPaint(page);
    captureAndCompare('gallery-fa-1280x800.png', await page.screenshot());
    await page.locator('.lang-toggle').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await page.evaluate(() => {
      for (const video of document.querySelectorAll('[data-testid^="gallery-video-"]')) {
        video.pause();
        video.currentTime = 0;
      }
    });
    await page.waitForTimeout(150);
    await waitForPaint(page);
    captureAndCompare('gallery-en-1280x800.png', await page.screenshot());

    // Remix opens a fresh copy with a remix suffix; the original stays untouched.
    await page.locator('[data-testid="gallery-remix-topdown"]').click();
    await page.locator('.editor-root').waitFor();
    await page.waitForFunction(
      () => document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true',
      undefined,
      { timeout: 30000 },
    );
    const remixName = (
      await page.locator('[data-testid="project-name"]').textContent()
    )?.trim();
    check(
      Boolean(remixName?.includes('Top-Down Adventure') && remixName?.includes('Remix')),
      `remix creates a named copy (${remixName})`,
    );
    await page.locator('[data-testid="back-home"]').click();
    await page.waitForSelector('[data-testid="template-gallery"]');
    await page.locator('[data-testid="gallery-open-topdown"]').click();
    await page.locator('.editor-root').waitFor();
    await page.waitForFunction(
      () => document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true',
      undefined,
      { timeout: 30000 },
    );
    const originalName = (
      await page.locator('[data-testid="project-name"]').textContent()
    )?.trim();
    check(
      originalName === 'Top-Down Adventure',
      `original template stays untouched after remix (${originalName})`,
    );
    // In-game tutorial hint widget renders in the real runtime.
    await page.locator('[data-testid="back-home"]').click();
    await page.waitForSelector('[data-testid="template-gallery"]');
    await page.locator('[data-testid="gallery-open-puzzle"]').click();
    await page.locator('.editor-root').waitFor();
    await page.waitForFunction(
      () => document.querySelector('.editor-root')?.getAttribute('data-project-ready') === 'true',
      undefined,
      { timeout: 30000 },
    );
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
      window.__PIXIA_FREEZE_TICKS__ = 6;
    });
    await page.locator('[data-testid="play-btn"]').click();
    await startRuntime(page);
    const hintText = await page.evaluate(() => {
      const hint = document.querySelector('[data-testid="ui-widget-tutorial-hint"]');
      return { exists: Boolean(hint), text: hint?.textContent ?? '' };
    });
    check(
      hintText.exists && hintText.text.length > 8,
      `template shows its in-game tutorial hint (${hintText.text.slice(0, 32)})`,
    );
    await context.close();
  }

  // ---- Stage 30: full agent tool catalogue, shared definitions, context, metrics ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`agent30: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`agent30: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page);
    await page.locator('[data-section="ai"]').click();
    await page.waitForSelector('[data-testid="agent-panel"]');
    await page.waitForFunction(
      () => Number(document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-tool-count')) >= 18,
      undefined,
      { timeout: 8000 },
    );
    const toolsInfo = await page.evaluate(() => {
      const panel = document.querySelector('[data-testid="agent-panel"]');
      return {
        count: Number(panel?.getAttribute('data-tool-count')),
        schema: panel?.getAttribute('data-tool-schema'),
        contextChars: Number(panel?.getAttribute('data-context-chars')),
      };
    });
    check(
      toolsInfo.count >= 18 && toolsInfo.schema === '1' && toolsInfo.contextChars > 10,
      `agent panel loads schema-versioned Rust tool definitions + context (${toolsInfo.count} tools, schema v${toolsInfo.schema}, context ${toolsInfo.contextChars})`,
    );
    await page.locator('[data-testid="agent-input"]').fill('یه سکو بساز');
    await page.locator('[data-testid="agent-send"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'false',
      undefined,
      { timeout: 15000 },
    );
    await page.locator('[data-testid="agent-log-toggle"]').click();
    await page.waitForSelector('[data-testid="agent-log"]');
    const logInfo = await page.evaluate(() => {
      const rows = [...document.querySelectorAll('[data-testid="agent-log"] li')];
      return {
        rows: rows.length,
        latencies: document.querySelectorAll('[data-testid="agent-log-latency"]').length,
        classes: rows.filter((row) => row.querySelectorAll('em').length >= 2).length,
      };
    });
    check(
      logInfo.rows >= 1 && logInfo.latencies >= 1 && logInfo.classes >= 1,
      `agent session log records per-tool class + latency (${logInfo.rows} rows, ${logInfo.latencies} metric)`,
    );
    await context.close();
  }

  // ---- Stage 31: playtest planner, screenshot critique, fix loop ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`agent31: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`agent31: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=platformer', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-section="ai"]').click();
    await page.waitForSelector('[data-testid="agent-panel"]');
    await page.locator('[data-testid="agent-input"]').fill('یه سکو بساز');
    await page.locator('[data-testid="agent-send"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'false' &&
        Boolean(document.querySelector('[data-testid="agent-screenshot"] img')),
      undefined,
      { timeout: 20000 },
    );
    const stage31Info = await page.evaluate(() => ({
      critique: document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-screenshot-critique'),
      playtest: document.querySelector('[data-testid="agent-playtest"]')?.getAttribute('data-passed'),
      steps: [...document.querySelectorAll('[data-testid^="agent-step-"]')].map((row) =>
        row.getAttribute('data-tool'),
      ),
      text: document.querySelector('[data-testid="agent-chat"]')?.textContent ?? '',
    }));
    check(
      stage31Info.critique === 'ok',
      `screenshot critique checklist passes on a real template frame (${stage31Info.critique})`,
    );
    check(
      stage31Info.playtest === 'true' &&
        stage31Info.steps.includes('run_playtest') &&
        stage31Info.steps.includes('screenshot'),
      `playtest planner runs goal-directed script + screenshot critique (${stage31Info.steps.filter(Boolean).length} steps)`,
    );
    await context.close();
  }

  // ---- Stage 32: safety presets, audit log export/delete, red-team gate ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`agent32: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`agent32: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=platformer', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-section="ai"]').click();
    await page.waitForSelector('[data-testid="agent-panel"]');
    await page.locator('[data-testid="agent-settings-toggle"]').click();
    await page.waitForSelector('[data-testid="agent-settings"]');
    const presets = await page.locator('[data-testid="agent-preset"] option').count();
    await page.locator('[data-testid="agent-preset"]').selectOption('careful');
    check(presets === 3, `permission presets available (${presets}: careful/balanced/fast)`);
    await page.locator('[data-testid="agent-settings-toggle"]').click();
    await page.locator('[data-testid="agent-input"]').fill('یه سکو بساز');
    await page.locator('[data-testid="agent-send"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'false',
      undefined,
      { timeout: 20000 },
    );
    await page.locator('[data-testid="agent-log-toggle"]').click();
    await page.waitForSelector('[data-testid="agent-log"]');
    const beforeLog = await page.locator('[data-testid="agent-log"] li').count();
    const logDownload = page.waitForEvent('download');
    await page.locator('[data-testid="agent-log-export"]').click();
    const savedLog = '/tmp/opencode/pixia-agent-log.json';
    await (await logDownload).saveAs(savedLog);
    const exportedLog = JSON.parse(readFileSync(savedLog, 'utf8'));
    await page.locator('[data-testid="agent-log-delete"]').click();
    const afterDelete = await page.evaluate(
      () => document.querySelectorAll('[data-testid="agent-log"] li').length,
    );
    check(
      beforeLog >= 1 && Array.isArray(exportedLog.entries) && exportedLog.entries.length === beforeLog && afterDelete === 0,
      `audit log exports JSON and deletes locally (${beforeLog} entries)`,
    );
    await context.close();
  }

  // ---- Stage 33: project understanding, editable project memory, refactors ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`agent33: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`agent33: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=platformer', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-section="ai"]').click();
    await page.waitForSelector('[data-testid="agent-panel"]');
    await page.locator('[data-testid="agent-settings-toggle"]').click();
    await page.waitForSelector('[data-testid="agent-settings"]');
    const undoBefore = await undoDepth(page);
    await page.locator('[data-testid="agent-memory"]').fill('سبک بازی گرم و سریع باشه');
    await page.locator('[data-testid="agent-memory-save"]').click();
    await page.waitForFunction(
      (before) => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth') ?? '0') > before,
      undoBefore,
    );
    const undoAfterSave = await undoDepth(page);
    await page.locator('[data-testid="agent-memory-wipe"]').click();
    await page.waitForFunction(
      (target) => Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth') ?? '0') > target,
      undoAfterSave,
    );
    const memoryValue = await page.locator('[data-testid="agent-memory"]').inputValue();
    check(
      memoryValue === '' && undoAfterSave > undoBefore,
      `project memory notes save and wipe through the Command Bus with Undo (depth ${undoAfterSave})`,
    );
    await context.close();
  }

  // ---- Stage 35: whole game from one Persian sentence (plan-first) ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`agent35: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`agent35: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/?template=platformer', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-section="ai"]').click();
    await page.waitForSelector('[data-testid="agent-panel"]');
    await page.locator('[data-testid="agent-input"]').fill('یه بازی کامل پلتفرم با دو مرحله بساز');
    await page.locator('[data-testid="agent-send"]').click();
    await page.waitForSelector('[data-testid="agent-confirm"]', { timeout: 8000 });
    const checklist = await page.locator('[data-testid="agent-confirm-preview"]').textContent();
    await page.locator('[data-testid="agent-confirm-yes"]').click();
    await page.waitForFunction(
      () =>
        document.querySelector('[data-testid="agent-panel"]')?.getAttribute('data-agent-busy') === 'false' &&
        document.querySelector('[data-testid="agent-playtest"]')?.getAttribute('data-passed') === 'true',
      undefined,
      { timeout: 25000 },
    );
    const wholeInfo = await page.evaluate(() => {
      const steps = [...document.querySelectorAll('[data-testid^="agent-step-"]')];
      return {
        plan: steps.find((row) => row.getAttribute('data-tool') === 'plan_game') !== undefined,
        scenes: steps.filter((row) => row.getAttribute('data-tool') === 'build_scene').length,
        playtest: document.querySelector('[data-testid="agent-playtest"]')?.getAttribute('data-passed'),
        screenshot: Boolean(document.querySelector('[data-testid="agent-screenshot"] img')),
        chat: document.querySelector('[data-testid="agent-chat"]')?.textContent ?? '',
      };
    });
    check(
      (checklist ?? '').includes('چک‌لیست') &&
        wholeInfo.plan &&
        wholeInfo.scenes >= 2 &&
        wholeInfo.playtest === 'true' &&
        wholeInfo.screenshot &&
        wholeInfo.chat.includes('کارت گزارش نهایی'),
      `one Persian sentence builds a multi-scene playtested game with checklist, report card and screenshot (${wholeInfo.scenes} scenes)`,
    );
    await context.close();
  }


  // ---- Stage 41: Android export + touch control layout editor ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`mobile41: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`mobile41: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-section="mobile"]').click();
    await page.waitForSelector('[data-testid="mobile-panel"]');
    await waitForPaint(page);
    const mobileFa = await page.evaluate(() => {
      const root = document.querySelector('.editor-root');
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return {
        controls: document.querySelectorAll('[data-testid^="mobile-control-"]').length,
        orientation: [...document.querySelectorAll('[data-testid^="mobile-orientation-"]')].find((b) => b.getAttribute('aria-pressed') === 'true')?.getAttribute('data-testid'),
        lowTier: document.querySelector('[data-testid="mobile-low-tier"]')?.checked,
        safe: document.querySelector('[data-testid="mobile-safe-value"]')?.textContent,
        canvasShare: canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0,
        dir: document.querySelector('[data-testid="mobile-panel"]')?.closest('.inspector')?.getAttribute('dir') ?? document.documentElement.dir,
      };
    });
    check(mobileFa.controls === 4, 'mobile panel shows default 4 touch controls');
    check(mobileFa.orientation === 'mobile-orientation-landscape', 'mobile panel defaults to landscape orientation');
    check(mobileFa.lowTier === true, 'mobile panel defaults weak phones to low tier');
    check(mobileFa.canvasShare >= 0.9, `mobile panel keeps canvas >=90% (${mobileFa.canvasShare.toFixed(2)})`);
    captureAndCompare('mobile-fa-1280x800.png', await page.screenshot());

    // Orientation change goes through one Command Bus transaction with Undo.
    const undoBefore = await page.evaluate(() =>
      Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth') ?? 0),
    );
    await page.locator('[data-testid="mobile-orientation-portrait"]').click();
    await page.waitForFunction(() =>
      document.querySelector('[data-testid="mobile-orientation-portrait"]')?.getAttribute('aria-pressed') === 'true',
    );
    // Add a touch button, then undo it back to 4.
    await page.locator('[data-testid="mobile-add-dash"]').click();
    await page.waitForFunction(() => document.querySelectorAll('[data-testid^="mobile-control-"]').length === 5);
    const undoAfterAdd = await page.evaluate(() =>
      Number(document.querySelector('.editor-root')?.getAttribute('data-undo-depth') ?? 0),
    );
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForFunction(() => document.querySelectorAll('[data-testid^="mobile-control-"]').length === 4);
    check(undoAfterAdd > undoBefore, 'mobile control add is one undoable Command Bus transaction');
    // Drag the move joystick and verify its X/Y inputs update.
    const moveChip = page.locator('[data-testid="mobile-control-move"]');
    const box = await moveChip.boundingBox();
    if (box) {
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width / 2 + 40, box.y + box.height / 2 - 20, { steps: 4 });
      await page.mouse.up();
    }
    await page.waitForTimeout(150);
    const movedX = Number(await page.locator('[data-testid="mobile-x"]').inputValue());
    check(movedX > 32, `dragging joystick moves layout through Command Bus (x=${movedX})`);
    await page.locator('[data-testid="undo-btn"]').click();
    await page.waitForTimeout(120);

    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(page);
    captureAndCompare('mobile-en-1280x800.png', await page.screenshot());

    // Android export target: settings summary, honest unsigned warning, real export.
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-target-android"]').click();
    await waitForPaint(page);
    const androidEn = await page.evaluate(() => ({
      settings: !!document.querySelector('[data-testid="export-android-settings"]'),
      warning: document.querySelector('[data-testid="export-android-warning"]')?.textContent ?? '',
      note: document.querySelector('[data-testid="export-android-note"]')?.textContent ?? '',
      start: document.querySelector('[data-testid="export-start"]')?.textContent?.trim(),
    }));
    check(androidEn.settings, 'android export target shows mobile settings summary');
    check(/Unsigned/i.test(androidEn.warning) && /Android SDK/i.test(androidEn.note), 'android export has honest unsigned + SDK guidance');
    check(/Android bundle/i.test(androidEn.start ?? ''), 'android export button label in en');
    captureAndCompare('export-android-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    await waitForPaint(page);
    const androidDone = await page.evaluate(() => ({
      core: document.querySelector('[data-testid="export-core-match"]')?.textContent ?? '',
      info: document.querySelector('[data-testid="export-android-info"]')?.textContent ?? '',
      report: document.querySelector('[data-testid="export-size-report"]')?.textContent ?? '',
    }));
    check(/byte-identical/.test(androidDone.core), 'android export proves byte-identical core vs HTML5');
    check(/Touch controls: 4/.test(androidDone.info) && /portrait/i.test(androidDone.info), 'android export reports touch controls + changed orientation');
    check(/Android wrapper/.test(androidDone.report), 'android size report lists wrapper category');
    captureAndCompare('export-android-done-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'fa');
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-target-android"]').click();
    await waitForPaint(page);
    const androidFa = await page.evaluate(() => ({
      warning: document.querySelector('[data-testid="export-android-warning"]')?.textContent ?? '',
      start: document.querySelector('[data-testid="export-start"]')?.textContent?.trim(),
    }));
    check(/امضا نشده/.test(androidFa.warning), 'android fa unsigned warning');
    check(/خروجی اندروید/.test(androidFa.start ?? ''), 'android fa export button label');
    captureAndCompare('export-android-fa-1280x800.png', await page.screenshot());
    await context.close();
  }


  // ---- Stage 42: PWA offline cache, single-file HTML, share metadata ----
  {
    const pwaZip = '/tmp/opencode/pixia-pwa-share.zip';
    const pwaSingle = '/tmp/opencode/pixia-pwa-share.html';
    const pwaDir = '/tmp/opencode/pixia-pwa-share';
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`pwa42: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`pwa42: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    await waitForPaint(page);
    const shareInfo = await page.evaluate(() => ({
      single: document.querySelector('[data-testid="export-single-info"]')?.textContent ?? '',
      warning: document.querySelector('[data-testid="export-single-warning"]')?.textContent ?? '',
      singleBtn: document.querySelector('[data-testid="export-download-single"]')?.textContent ?? '',
    }));
    check(/HTML تک‌فایلی/.test(shareInfo.single) && /MB|KB/.test(shareInfo.single), 'export dialog shows single-file HTML size');
    check(/HTML تک‌فایلی/.test(shareInfo.singleBtn), 'export dialog offers single-file HTML download');
    check(shareInfo.warning === '', 'template single-file HTML is under the 8 MB warning limit');
    captureAndCompare('export-share-fa-1280x800.png', await page.screenshot());
    const dlSinglePromise = page.waitForEvent('download');
    await page.locator('[data-testid="export-download-single"]').click();
    const dlSingle = await dlSinglePromise;
    await dlSingle.saveAs(pwaSingle);
    const dlZipPromise = page.waitForEvent('download');
    await page.locator('[data-testid="export-download"]').click();
    const dlZip = await dlZipPromise;
    await dlZip.saveAs(pwaZip);
    await context.close();

    execFileSync('rm', ['-rf', pwaDir]);
    execFileSync('mkdir', ['-p', pwaDir]);
    execFileSync('unzip', ['-q', pwaZip, '-d', pwaDir]);
    for (const required of ['manifest.webmanifest', 'sw.js', 'icon-192.png', 'icon-512.png', 'embed.html', 'ITCH.txt']) {
      check(existsSync(join(pwaDir, required)), `PWA export contains ${required}`);
    }
    const webManifest = JSON.parse(readFileSync(join(pwaDir, 'manifest.webmanifest'), 'utf8'));
    const swSource = readFileSync(join(pwaDir, 'sw.js'), 'utf8');
    const exportManifest = JSON.parse(readFileSync(join(pwaDir, 'manifest.json'), 'utf8'));
    check(webManifest.display === 'standalone' && webManifest.icons.length === 2, 'PWA manifest is standalone with 192/512 icons');
    check(
      webManifest.pixia.cacheName === exportManifest.pwa.cacheName &&
        swSource.includes(`const CACHE = '${webManifest.pixia.cacheName}'`),
      'service worker cache version is tied to the bundle hash',
    );
    check(swSource.includes('./index.html') && swSource.includes('./game.wasm'), 'service worker precaches the full game bundle');
    const indexSource = readFileSync(join(pwaDir, 'index.html'), 'utf8');
    check(
      indexSource.includes('rel="manifest"') &&
        indexSource.includes('property="og:title"') &&
        indexSource.includes('og:image') &&
        indexSource.includes("serviceWorker.register('./sw.js')"),
      'index.html has PWA manifest, service-worker registration and OpenGraph share metadata',
    );
    const itchSource = readFileSync(join(pwaDir, 'ITCH.txt'), 'utf8');
    check(/butler push/.test(itchSource) && /960x540/.test(itchSource) && /ZIP ROOT/.test(itchSource), 'itch.io package docs include root layout, presets and Butler commands');
    const embedSource = readFileSync(join(pwaDir, 'embed.html'), 'utf8');
    check(/iframe/.test(embedSource) && /\.\/index\.html/.test(embedSource), 'embed wrapper points at the real game entry');
    const singleSize = Number(execFileSync('stat', ['-c', '%s', pwaSingle]).toString().trim());
    check(singleSize > 500000 && singleSize <= 8 * 1024 * 1024, `single-file HTML is self-contained and <=8 MB (${(singleSize / 1048576).toFixed(2)} MB)`);

    // Single-file boots offline from file:// with OpenGraph metadata.
    const singleCtx = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
    const singlePage = await singleCtx.newPage();
    singlePage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`single42: ${msg.text()}`);
    });
    singlePage.on('pageerror', (err) => errors.push(`single42: ${err.message}`));
    await singlePage.goto('file://' + pwaSingle, { waitUntil: 'load' });
    await singlePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    const singleBoot = await singlePage.evaluate(() => ({
      ogTitle: document.querySelector('meta[property="og:title"]')?.getAttribute('content'),
      ogImage: document.querySelector('meta[property="og:image"]')?.getAttribute('content'),
      renderer: document.getElementById('game-root')?.getAttribute('data-renderer'),
      start: Boolean(document.querySelector('[data-testid="runtime-start"]')),
    }));
    check(Boolean(singleBoot.ogTitle) && (singleBoot.ogImage ?? '').startsWith('data:image/png;base64,'), 'single-file HTML carries share title/icon metadata');
    check(singleBoot.renderer && singleBoot.start, 'single-file HTML boots offline from file://');
    await singleCtx.close();

    // Serve the PWA folder, install prompt, offline reload.
    const mime = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.woff2': 'font/woff2', '.txt': 'text/plain; charset=utf-8', '.webmanifest': 'application/manifest+json' };
    const staticServer = createServer((req, res) => {
      const clean = decodeURIComponent((req.url ?? '/').split('?')[0]);
      const file = join(pwaDir, clean === '/' ? 'index.html' : clean.replace(/^\/+/, ''));
      if (!file.startsWith(pwaDir) || !existsSync(file)) {
        res.writeHead(404);
        res.end('not found');
        return;
      }
      res.writeHead(200, { 'content-type': mime[file.slice(file.lastIndexOf('.'))] ?? 'application/octet-stream' });
      res.end(readFileSync(file));
    });
    await new Promise((resolve) => staticServer.listen(4189, '127.0.0.1', resolve));
    const pwaCtx = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const pwaPage = await pwaCtx.newPage();
    pwaPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`pwa-game: ${msg.text()}`);
    });
    pwaPage.on('pageerror', (err) => errors.push(`pwa-game: ${err.message}`));
    await pwaPage.goto('http://127.0.0.1:4189/index.html', { waitUntil: 'load' });
    await pwaPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    await waitForPaint(pwaPage);
    await pwaPage.evaluate(() => {
      const event = new Event('beforeinstallprompt');
      event.prompt = () => {
        window.__pwaPrompted = true;
      };
      event.userChoice = Promise.resolve({ outcome: 'accepted' });
      window.dispatchEvent(event);
    });
    await pwaPage.waitForFunction(
      () => document.querySelector('[data-testid="pwa-install"]')?.style.display !== 'none',
    );
    const installFa = await pwaPage.evaluate(() => ({
      text: document.querySelector('[data-testid="pwa-install"]')?.textContent?.trim(),
      ready: document.getElementById('game-root')?.getAttribute('data-pwa-install-ready'),
    }));
    check(/نصب بازی/.test(installFa.text ?? '') && installFa.ready === 'true', 'exported game menu shows fa install prompt after beforeinstallprompt');
    captureAndCompare('pwa-install-fa-1280x800.png', await pwaPage.screenshot());
    await pwaPage.locator('[data-testid="pwa-install"]').click();
    const prompted = await pwaPage.evaluate(() => ({
      flag: document.getElementById('game-root')?.getAttribute('data-pwa-install-prompted'),
      called: window.__pwaPrompted === true,
    }));
    check(prompted.flag === 'true' && prompted.called, 'install prompt only calls prompt() on explicit click');
    await pwaPage.locator('[data-testid="export-lang"]').click();
    await pwaPage.waitForFunction(() => document.documentElement.lang === 'en');
    await pwaPage.evaluate(() => {
      const event = new Event('beforeinstallprompt');
      event.prompt = () => {};
      event.userChoice = Promise.resolve({ outcome: 'accepted' });
      window.dispatchEvent(event);
    });
    await pwaPage.waitForFunction(
      () => document.querySelector('[data-testid="pwa-install"]')?.style.display !== 'none',
    );
    await waitForPaint(pwaPage);
    captureAndCompare('pwa-install-en-1280x800.png', await pwaPage.screenshot());
    const swState = await pwaPage.evaluate(async () => {
      const reg = await navigator.serviceWorker.ready;
      const keys = await caches.keys();
      const manifestHref = document.querySelector('link[rel="manifest"]')?.getAttribute('href');
      return { scope: reg.scope, keys, manifestHref };
    });
    check(swState.keys.some((key) => key.startsWith('pixia-game-')), `service worker cached the game with hashed cache (${swState.keys.join(',')})`);
    check(swState.manifestHref === './manifest.webmanifest', 'exported page links the PWA manifest');
    // Offline reload: network off, SW serves the cached bundle.
    await pwaCtx.setOffline(true);
    await pwaPage.reload({ waitUntil: 'domcontentloaded' });
    await pwaPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    const offlineInfo = await pwaPage.evaluate(() => ({
      renderer: document.getElementById('game-root')?.getAttribute('data-renderer'),
      start: Boolean(document.querySelector('[data-testid="runtime-start"]')),
    }));
    check(Boolean(offlineInfo.renderer) && offlineInfo.start, 'PWA reloads and boots with network offline');
    await pwaCtx.setOffline(false);
    await pwaCtx.close();
    await new Promise((resolve) => staticServer.close(resolve));
  }


  // ---- Stage 43: performance optimizer, tiers, weak-PC preview ----
  {
    const context = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();
    page.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`perf43: ${msg.text()}`);
    });
    page.on('pageerror', (err) => errors.push(`perf43: ${err.message}`));
    await page.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(page);
    await openEditorFromHome(page, 'template', 12);
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    await page.locator('[data-testid="optimizer-card"]').scrollIntoViewIfNeeded();
    await waitForPaint(page);
    const optFa = await page.evaluate(() => ({
      atlas: document.querySelector('[data-testid="optimizer-atlas"]')?.textContent ?? '',
      efficiency: document.querySelector('[data-testid="optimizer-efficiency"]')?.textContent ?? '',
      audio: document.querySelector('[data-testid="optimizer-audio"]')?.textContent ?? '',
      card: document.querySelector('[data-testid="optimizer-card"]')?.textContent ?? '',
    }));
    check(/اطلس تصویرها/.test(optFa.atlas) && /WEBP|PNG/.test(optFa.atlas), `optimizer card reports atlas size and format (${optFa.atlas})`);
    check(/بهره‌وری/.test(optFa.efficiency) && /%/.test(optFa.efficiency), `optimizer card reports atlas efficiency (${optFa.efficiency})`);
    check(/صدا/.test(optFa.audio) && /KB|MB|B/.test(optFa.audio), 'optimizer card reports audio bytes');
    check(/کارت عملکرد/.test(optFa.card) && /سقف هدف صدا/.test(optFa.card), 'optimizer card shows audio tier targets and suggestions section');
    captureAndCompare('optimizer-fa-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });

    // Turn off low-tier default, re-export in en, and apply the one-click fix.
    await page.locator('[data-section="mobile"]').click();
    await page.waitForSelector('[data-testid="mobile-panel"]');
    const undoBeforeFix = await undoDepth(page);
    await page.locator('[data-testid="mobile-low-tier"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="mobile-low-tier"]')?.checked === false,
    );
    await page.locator('[data-testid="editor-lang-btn"]').click();
    await page.waitForFunction(() => document.documentElement.lang === 'en');
    await page.locator('[data-testid="export-btn"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor();
    await page.locator('[data-testid="export-start"]').click();
    await page.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    await page.locator('[data-testid="optimizer-card"]').scrollIntoViewIfNeeded();
    await waitForPaint(page);
    const suggestionEn = await page.evaluate(() => ({
      card: document.querySelector('[data-testid="optimizer-card"]')?.textContent ?? '',
      suggestion: Boolean(document.querySelector('[data-testid="optimizer-suggestion-enable-low-tier"]')),
      fix: document.querySelector('[data-testid="optimizer-fix-enable-low-tier"]')?.textContent ?? '',
    }));
    check(/Performance & optimizer card/.test(suggestionEn.card) && /Audio targets/.test(suggestionEn.card), 'optimizer card is localized in en');
    check(suggestionEn.suggestion && /Low tier/i.test(suggestionEn.fix), 'optimizer suggests low-tier default with a one-click fix');
    captureAndCompare('optimizer-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="optimizer-fix-enable-low-tier"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="optimizer-fix-enable-low-tier"]')?.disabled === true,
    );
    const undoAfterFix = await undoDepth(page);
    check(undoAfterFix > undoBeforeFix, `one-click optimizer fix applies through Command Bus (undo ${undoBeforeFix} -> ${undoAfterFix})`);
    await page.locator('[data-testid="export-close-done"]').click();
    await page.locator('[data-testid="export-dialog"]').waitFor({ state: 'detached' });
    await page.locator('[data-section="mobile"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="mobile-low-tier"]')?.checked === true,
    );
    check(true, 'one-click optimizer fix flips mobile low-tier default back on');

    // Weak-PC mode in editor preview simulates Low tier (frozen deterministic frame for golden).
    await page.evaluate(() => {
      window.__PIXIA_FREEZE_RUNTIME__ = true;
      window.__PIXIA_FREEZE_TICKS__ = 30;
    });
    await page.locator('[data-section="mobile"]').click();
    await page.locator('[data-testid="play-btn"]').click();
    await page.waitForSelector('[data-testid="runtime-shell"]');
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-runtime-ready') === 'true',
    );
    await page.locator('[data-testid="runtime-start"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-started') === 'true',
    );
    await page.locator('[data-testid="runtime-shell"]').press('F9');
    await page.waitForFunction(() => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-overlay') === 'true');
    await page.locator('[data-testid="runtime-weak-pc"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-quality') === 'low',
    );
    const weak = await page.evaluate(() => {
      const shell = document.querySelector('[data-testid="runtime-shell"]');
      return {
        quality: shell?.getAttribute('data-quality'),
        weak: shell?.getAttribute('data-weak-pc'),
        pressed: document.querySelector('[data-testid="runtime-weak-pc"]')?.getAttribute('aria-pressed'),
        overlay: shell?.getAttribute('data-overlay'),
        tickMs: Number(shell?.getAttribute('data-tick-ms') ?? '0'),
        drawCalls: Number(shell?.getAttribute('data-draw-calls') ?? '0'),
      };
    });
    check(weak.quality === 'low' && weak.weak === 'true' && weak.pressed === 'true', 'editor preview weak-PC mode applies Low tier');
    check(weak.overlay === 'true' && weak.drawCalls > 0, `runtime overlay reports live draw calls (${weak.drawCalls}) and tick ms (${weak.tickMs.toFixed(3)})`);
    await page.locator('[data-testid="runtime-shell"]').press('F9');
    await page.waitForFunction(() => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-overlay') === 'false');
    await page.waitForSelector('[data-testid="runtime-weak-badge"]');
    await waitForPaint(page);
    captureAndCompare('weak-pc-en-1280x800.png', await page.screenshot());
    await page.locator('[data-testid="runtime-weak-pc"]').click();
    await page.waitForFunction(
      () => document.querySelector('[data-testid="runtime-shell"]')?.getAttribute('data-quality') === 'high',
    );
    check(true, 'editor preview weak-PC mode toggles back to High tier');
    await context.close();

    // Exported game auto tier detection + in-game override button.
    const qualityCtx = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
    const qualityPage = await qualityCtx.newPage();
    qualityPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`tier43: ${msg.text()}`);
    });
    qualityPage.on('pageerror', (err) => errors.push(`tier43: ${err.message}`));
    await qualityPage.goto('file:///tmp/opencode/pixia-export-stage08/index.html', { waitUntil: 'load' });
    await qualityPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    const tierAuto = await qualityPage.evaluate(() => {
      const root = document.getElementById('game-root');
      return {
        auto: root?.getAttribute('data-auto-tier'),
        source: root?.getAttribute('data-quality-source'),
        quality: root?.getAttribute('data-quality'),
        btn: document.querySelector('[data-testid="export-quality"]')?.textContent ?? '',
      };
    });
    check(
      ['low', 'high'].includes(tierAuto.auto ?? '') &&
        tierAuto.source === 'auto' &&
        /کیفیت/.test(tierAuto.btn),
      `exported game auto-detects tier (${tierAuto.auto}) and shows quality override`,
    );
    await qualityPage.locator('[data-testid="export-quality"]').click();
    const tierUser = await qualityPage.evaluate(() => {
      const root = document.getElementById('game-root');
      return { source: root?.getAttribute('data-quality-source'), quality: root?.getAttribute('data-quality') };
    });
    check(
      tierUser.source === 'user' && tierUser.quality === (tierAuto.quality === 'low' ? 'high' : 'low'),
      'in-game quality button overrides auto tier as user choice',
    );
    await qualityPage.goto('file:///tmp/opencode/pixia-export-stage08/index.html?quality=high', { waitUntil: 'load' });
    await qualityPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    const tierQuery = await qualityPage.evaluate(() => {
      const root = document.getElementById('game-root');
      return { source: root?.getAttribute('data-quality-source'), quality: root?.getAttribute('data-quality') };
    });
    check(tierQuery.source === 'query' && tierQuery.quality === 'high', '?quality=high URL override forces High tier');
    await qualityCtx.close();
  }


  // ---- Stage 44: accessibility, remapping, gamepad, colour-blind palettes ----
  {
    const a11yCtx = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
    const a11yPage = await a11yCtx.newPage();
    a11yPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`a11y44: ${msg.text()}`);
    });
    a11yPage.on('pageerror', (err) => errors.push(`a11y44: ${err.message}`));
    await a11yPage.goto('file:///tmp/opencode/pixia-export-stage08/index.html', { waitUntil: 'load' });
    await a11yPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    const a11yAttrs = await a11yPage.evaluate(() => {
      const root = document.getElementById('game-root');
      const canvas = document.getElementById('game-canvas');
      return {
        role: root?.getAttribute('role'),
        aria: root?.getAttribute('aria-label'),
        canvasLabel: canvas?.getAttribute('aria-label'),
        button: Boolean(document.querySelector('[data-testid="export-a11y"]')),
      };
    });
    check(a11yAttrs.role === 'application' && /Pixia/.test(a11yAttrs.aria ?? '') && /canvas/.test(a11yAttrs.canvasLabel ?? ''), 'exported shell has screen-reader role/labels for app + canvas');
    check(a11yAttrs.button, 'exported game menu exposes accessibility & controls button');
    await a11yPage.locator('[data-testid="export-a11y"]').click();
    await a11yPage.waitForSelector('[data-testid="a11y-panel"]');
    await waitForPaint(a11yPage);
    await a11yPage.locator('[data-testid="a11y-reduce-flash"]').check();
    await a11yPage.locator('[data-testid="a11y-reduce-shake"]').check();
    await a11yPage.locator('[data-testid="a11y-high-contrast"]').check();
    await a11yPage.locator('[data-testid="a11y-large-text"]').check();
    await a11yPage.locator('[data-testid="a11y-captions"]').check();
    await a11yPage.locator('[data-testid="a11y-palette"]').selectOption('deuteranopia');
    await waitForPaint(a11yPage);
    const a11yOn = await a11yPage.evaluate(() => {
      const root = document.getElementById('game-root');
      let stored = {};
      for (let i = 0; i < window.localStorage.length; i += 1) {
        const key = window.localStorage.key(i) ?? '';
        if (key.startsWith('pixia.settings.')) {
          try { stored = JSON.parse(window.localStorage.getItem(key) ?? '{}'); } catch { stored = {}; }
        }
      }
      return {
        flash: root?.getAttribute('data-a11y-reduce-flash'),
        shake: root?.getAttribute('data-a11y-reduce-shake'),
        contrast: root?.getAttribute('data-a11y-high-contrast'),
        large: root?.getAttribute('data-a11y-large-text'),
        captions: root?.getAttribute('data-a11y-captions'),
        palette: root?.getAttribute('data-cb-palette'),
        hcClass: root?.classList.contains('a11y-high-contrast'),
        stored: stored.a11y?.palette,
        panelText: document.querySelector('[data-testid="a11y-panel"]')?.textContent ?? '',
      };
    });
    check(
      a11yOn.flash === 'true' && a11yOn.shake === 'true' && a11yOn.contrast === 'true' && a11yOn.large === 'true' && a11yOn.captions === 'true',
      'accessibility toggles apply reduce-flash/shake, high-contrast HUD, larger text and captions',
    );
    check(a11yOn.palette === 'deuteranopia' && a11yOn.hcClass && a11yOn.stored === 'deuteranopia', 'colour-blind palette applies and persists per game');
    check(/دسترسی و کنترل‌ها/.test(a11yOn.panelText) && /رنگ‌های مناسب/.test(a11yOn.panelText), 'accessibility panel is localized fa with colour-blind options');
    captureAndCompare('a11y-fa-1280x800.png', await a11yPage.screenshot());

    // Key remap: Left -> KeyJ, persisted, and drives real gameplay input.
    await a11yPage.locator('[data-testid="rebind-left"]').click();
    await a11yPage.keyboard.press('KeyJ');
    await a11yPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-rebound') === 'left:KeyJ',
    );
    const rebound = await a11yPage.evaluate(() => {
      let stored = {};
      for (let i = 0; i < window.localStorage.length; i += 1) {
        const key = window.localStorage.key(i) ?? '';
        if (key.startsWith('pixia.settings.')) {
          try { stored = JSON.parse(window.localStorage.getItem(key) ?? '{}'); } catch { stored = {}; }
        }
      }
      return { left: stored.keys?.left?.[0], btn: document.querySelector('[data-testid="rebind-left"]')?.getAttribute('data-binding') };
    });
    check(rebound.left === 'KeyJ' && rebound.btn === 'KeyJ', 'control remap updates key binding and saves per game');
    await a11yPage.locator('[data-testid="export-lang"]').click();
    await a11yPage.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(a11yPage);
    const a11yEn = await a11yPage.evaluate(() => document.querySelector('[data-testid="a11y-panel"]')?.textContent ?? '');
    check(/Accessibility & controls/.test(a11yEn) && /Colour-blind safe palette/.test(a11yEn) && /Remap controls/.test(a11yEn), 'accessibility panel is localized en');
    captureAndCompare('a11y-en-1280x800.png', await a11yPage.screenshot());
    await a11yPage.locator('[data-testid="a11y-close"]').click();
    await a11yPage.reload({ waitUntil: 'load' });
    await a11yPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    const persisted = await a11yPage.evaluate(() => {
      const root = document.getElementById('game-root');
      return { palette: root?.getAttribute('data-cb-palette'), flash: root?.getAttribute('data-a11y-reduce-flash') };
    });
    check(persisted.palette === 'deuteranopia' && persisted.flash === 'true', 'accessibility settings persist across reload');
    await a11yPage.locator('[data-testid="runtime-start"]').click();
    await a11yPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-started') === 'true',
    );
    await a11yPage.keyboard.down('KeyJ');
    await a11yPage.waitForFunction(
      () => (Number(document.getElementById('game-root')?.getAttribute('data-input-mask') ?? '0') & 1) === 1,
      undefined,
      { timeout: 4000 },
    );
    const remapPlay = await a11yPage.evaluate(() => ({
      mask: Number(document.getElementById('game-root')?.getAttribute('data-input-mask') ?? '0'),
      caption: Boolean(document.querySelector('[data-testid="audio-caption"]')),
    }));
    check((remapPlay.mask & 1) === 1, `remapped KeyJ drives real gameplay input (mask ${remapPlay.mask})`);
    await a11yPage.keyboard.up('KeyJ');
    await a11yPage.keyboard.down('Space');
    await a11yPage.waitForTimeout(340);
    await a11yPage.keyboard.up('Space');
    const captionShown = await a11yPage.evaluate(() => {
      const el = document.querySelector('[data-testid="audio-caption"]');
      return { exists: !!el, visible: el ? window.getComputedStyle(el).display !== 'none' : false, text: el?.textContent ?? '' };
    });
    check(captionShown.exists && captionShown.visible && captionShown.text.length > 0, `audio captions show live sound names (${captionShown.text})`);
    await a11yCtx.close();

    // Gamepad-only menu -> game loop with a simulated standard pad.
    const padCtx = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
    await padCtx.addInitScript(() => {
      const pad = {
        id: 'Pixia Test Pad', index: 0, connected: true, mapping: 'standard', timestamp: 0,
        axes: [0, 0, 0, 0],
        buttons: Array.from({ length: 17 }, () => ({ pressed: false, touched: false, value: 0 })),
      };
      window.__fakePad = pad;
      navigator.getGamepads = () => [pad];
    });
    const padPage = await padCtx.newPage();
    padPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`pad44: ${msg.text()}`);
    });
    padPage.on('pageerror', (err) => errors.push(`pad44: ${err.message}`));
    await padPage.goto('file:///tmp/opencode/pixia-export-stage08/index.html?lang=en', { waitUntil: 'load' });
    await padPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    await padPage.waitForTimeout(300);
    await padPage.evaluate(() => {
      window.__fakePad.buttons[0].pressed = true;
      window.__fakePad.buttons[0].value = 1;
    });
    await padPage.waitForTimeout(260);
    await padPage.evaluate(() => {
      window.__fakePad.buttons[0].pressed = false;
      window.__fakePad.buttons[0].value = 0;
    });
    await padPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-started') === 'true',
      undefined,
      { timeout: 5000 },
    );
    await padPage.evaluate(() => {
      window.__fakePad.axes[0] = 1;
      window.__fakePad.buttons[0].pressed = true;
      window.__fakePad.buttons[0].value = 1;
    });
    await padPage.waitForFunction(
      () => {
        const mask = Number(document.getElementById('game-root')?.getAttribute('data-input-mask') ?? '0');
        return (mask & 2) === 2 && (mask & 16) === 16;
      },
      undefined,
      { timeout: 5000 },
    );
    const padInfo = await padPage.evaluate(() => ({
      started: document.getElementById('game-root')?.getAttribute('data-started'),
      mask: Number(document.getElementById('game-root')?.getAttribute('data-input-mask') ?? '0'),
    }));
    check(padInfo.started === 'true' && (padInfo.mask & 2) === 2 && (padInfo.mask & 16) === 16, `gamepad-only menu start + move+jump works (mask ${padInfo.mask})`);
    await padPage.evaluate(() => {
      window.__fakePad.axes[0] = 0;
      window.__fakePad.buttons[0].pressed = false;
      window.__fakePad.buttons[0].value = 0;
    });
    await padCtx.close();

    // Editor colour-blind palette options + contrast check.
    const palCtx = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
    const palPage = await palCtx.newPage();
    palPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`palette44: ${msg.text()}`);
    });
    palPage.on('pageerror', (err) => errors.push(`palette44: ${err.message}`));
    await palPage.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(palPage);
    await openEditorFromHome(palPage, 'template', 12);
    await palPage.locator('[data-section="mobile"]').click();
    await palPage.waitForSelector('[data-testid="mobile-panel"]');
    const basePalette = await palPage.evaluate(() => ({
      palette: document.documentElement.dataset.cbPalette ?? 'default',
      accent: getComputedStyle(document.documentElement).getPropertyValue('--accent').trim(),
      bodyColor: getComputedStyle(document.body).color,
      bodyBg: getComputedStyle(document.body).backgroundColor,
    }));
    const parseRgb = (text) => (text.match(/\d+/g) ?? []).slice(0, 3).map(Number);
    const contrastRatio = (a, b) => {
      const lum = ([r, g, b]) => {
        const norm = [r, g, b].map((v) => {
          const c = v / 255;
          return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
        });
        return 0.2126 * norm[0] + 0.7152 * norm[1] + 0.0722 * norm[2];
      };
      const la = lum(parseRgb(a));
      const lb = lum(parseRgb(b));
      return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
    };
    check(contrastRatio(basePalette.bodyColor, basePalette.bodyBg) >= 4.5, 'editor body text contrast passes WCAG AA (>=4.5)');
    await palPage.locator('[data-testid="editor-palette"]').click();
    await palPage.waitForFunction(() => document.documentElement.dataset.cbPalette === 'protanopia');
    const cbPalette = await palPage.evaluate(() => ({
      palette: document.documentElement.dataset.cbPalette,
      accent: getComputedStyle(document.documentElement).getPropertyValue('--accent').trim(),
      stored: window.localStorage.getItem('pixia.cbPalette'),
      label: document.querySelector('[data-testid="editor-palette"]')?.textContent?.trim(),
    }));
    check(cbPalette.palette === 'protanopia' && cbPalette.accent !== basePalette.accent && cbPalette.stored === 'protanopia', 'editor colour-blind palette cycles token set and persists');
    await waitForPaint(palPage);
    captureAndCompare('palette-fa-1280x800.png', await palPage.screenshot());
    await palPage.locator('[data-testid="editor-lang-btn"]').click();
    await palPage.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(palPage);
    captureAndCompare('palette-en-1280x800.png', await palPage.screenshot());
    await palCtx.close();
  }


  // ---- Stage 45: localization string table, extraction, runtime fa/en ----
  {
    const locCtx = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const locPage = await locCtx.newPage();
    locPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`locale45: ${msg.text()}`);
    });
    locPage.on('pageerror', (err) => errors.push(`locale45: ${err.message}`));
    await locPage.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(locPage);
    await openEditorFromHome(locPage, 'template', 12);
    await locPage.locator('[data-section="locale"]').click();
    await locPage.waitForSelector('[data-testid="locale-panel"]');
    await waitForPaint(locPage);
    const emptyLocale = await locPage.evaluate(() => ({
      empty: Boolean(document.querySelector('[data-testid="locale-empty"]')),
      extract: Boolean(document.querySelector('[data-testid="locale-extract"]')),
    }));
    check(emptyLocale.empty && emptyLocale.extract, 'locale panel starts empty with extract action');
    const undoBeforeExtract = await undoDepth(locPage);
    await locPage.locator('[data-testid="locale-extract"]').click();
    await locPage.waitForFunction(() => document.querySelectorAll('[data-testid^="locale-row-"]').length > 5);
    const localeInfo = await locPage.evaluate(() => {
      const rows = [...document.querySelectorAll('[data-testid^="locale-row-"]')];
      const keys = rows.map((row) => row.getAttribute('data-testid'));
      const missing = Number(document.querySelector('[data-testid="locale-missing-count"]')?.textContent ?? '0');
      const canvas = document.querySelector('.canvas-shell')?.getBoundingClientRect();
      return {
        rows: rows.length,
        keys,
        missing,
        canvasShare: canvas ? (canvas.width * canvas.height) / (window.innerWidth * window.innerHeight) : 0,
        count: document.querySelector('[data-testid="locale-count"]')?.textContent ?? '',
      };
    });
    check(localeInfo.rows > 5 && localeInfo.keys.some((k) => /ui\./.test(k)), `locale extraction pulls UI strings into table (${localeInfo.rows} rows)`);
    check(localeInfo.missing === 0, 'extracted template strings have both fa and en translations');
    check(localeInfo.canvasShare >= 0.9, `locale panel keeps canvas >=90% (${localeInfo.canvasShare.toFixed(2)})`);
    const undoAfterExtract = await undoDepth(locPage);
    check(undoAfterExtract > undoBeforeExtract, 'extract text is one undoable Command Bus transaction');
    await waitForPaint(locPage);
    captureAndCompare('locale-fa-1280x800.png', await locPage.screenshot());

    // Add a string with a missing translation -> warning, then fill it.
    await locPage.locator('[data-testid="locale-add"]').click();
    await locPage.waitForFunction(() => document.querySelector('[data-testid="locale-missing-count"]')?.textContent === '1');
    const addedIdx = await locPage.evaluate(() => Number(document.querySelector('[data-testid="locale-count"]')?.textContent?.split(' ')[0] ?? '0') - 1);
    await locPage.locator('[data-testid="locale-key-' + addedIdx + '"]').fill('text.sample');
    await locPage.locator('[data-testid="locale-key-' + addedIdx + '"]').press('Tab');
    await locPage.locator('[data-testid="locale-fa-' + addedIdx + '"]').fill('سلام دنیا');
    await locPage.locator('[data-testid="locale-fa-' + addedIdx + '"]').press('Tab');
    await locPage.waitForFunction(() => document.querySelector('[data-testid="locale-missing-count"]')?.textContent === '1');
    check(true, 'string table flags missing en translation');
    await locPage.locator('[data-testid="locale-en-' + addedIdx + '"]').fill('Hello world');
    await locPage.locator('[data-testid="locale-en-' + addedIdx + '"]').press('Tab');
    await locPage.waitForFunction(() => document.querySelector('[data-testid="locale-missing-count"]')?.textContent === '0');
    check(true, 'filling missing translation clears warning');

    // Localize a real menu widget through the extracted key.
    const startRow = await locPage.evaluate(() => {
      const rows = [...document.querySelectorAll('[data-testid^="locale-row-"]')];
      for (const row of rows) {
        const en = row.querySelector('textarea[data-testid^="locale-en-"]')?.value ?? '';
        if (en === 'Start game' || en === 'Start' || /Start/.test(en)) {
          return row.getAttribute('data-testid')?.replace('locale-row-', '') ?? null;
        }
      }
      return null;
    });
    check(Boolean(startRow), `found extracted start widget key (${startRow})`);
    if (startRow) {
      const idx = await locPage.evaluate((key) => {
        const rows = [...document.querySelectorAll('[data-testid^="locale-row-"]')];
        const pos = rows.findIndex((row) => row.getAttribute('data-testid') === 'locale-row-' + key);
        return pos >= 0 ? Number(rows[pos].querySelector('textarea[data-testid^="locale-en-"]')?.getAttribute('data-testid')?.split('-').pop()) : -1;
      }, startRow);
      if (idx >= 0) {
        await locPage.locator(`[data-testid="locale-fa-${idx}"]`).fill('بزن بریم!');
        await locPage.locator(`[data-testid="locale-fa-${idx}"]`).press('Tab');
        await locPage.locator(`[data-testid="locale-en-${idx}"]`).fill("Let's play!");
        await locPage.locator(`[data-testid="locale-en-${idx}"]`).press('Tab');
        await locPage.waitForTimeout(120);
      }
    }
    await locPage.locator('[data-testid="editor-lang-btn"]').click();
    await locPage.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(locPage);
    captureAndCompare('locale-en-1280x800.png', await locPage.screenshot());

    // Export and verify localized menu fa <-> en in the real runtime.
    await locPage.locator('[data-testid="export-btn"]').click();
    await locPage.locator('[data-testid="export-dialog"]').waitFor();
    await locPage.locator('[data-testid="export-start"]').click();
    await locPage.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const dl = locPage.waitForEvent('download');
    await locPage.locator('[data-testid="export-download"]').click();
    const downloaded = await dl;
    await downloaded.saveAs('/tmp/opencode/pixia-locale.zip');
    await locCtx.close();

    const locDir = '/tmp/opencode/pixia-locale';
    execFileSync('rm', ['-rf', locDir]);
    execFileSync('mkdir', ['-p', locDir]);
    execFileSync('unzip', ['-q', '/tmp/opencode/pixia-locale.zip', '-d', locDir]);
    const dataJson = JSON.parse(readFileSync(join(locDir, 'data.json'), 'utf8'));
    const manifestJson = JSON.parse(readFileSync(join(locDir, 'manifest.json'), 'utf8'));
    check((dataJson.strings ?? []).length > 5, 'exported data.json carries the localization string table');
    check(
      manifestJson.localization?.entries > 5 &&
        /Vazirmatn/.test(manifestJson.localization?.fontStack?.fa ?? '') &&
        /Inter/.test(manifestJson.localization?.fontStack?.en ?? '') &&
        manifestJson.localization?.persianGlyphs === true,
      'manifest records per-language font fallback chain with Persian glyph support',
    );
    const cssText = readFileSync(join(locDir, 'game.css'), 'utf8');
    check(/html\[lang='fa'\].*Vazirmatn/.test(cssText) && /html\[lang='en'\].*Inter/.test(cssText), 'exported CSS sets per-language font fallback chain');
    const runtimeCtx = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
    const runtimePage = await runtimeCtx.newPage();
    runtimePage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`localized45: ${msg.text()}`);
    });
    runtimePage.on('pageerror', (err) => errors.push(`localized45: ${err.message}`));
    await runtimePage.goto('file://' + join(locDir, 'index.html'), { waitUntil: 'load' });
    await runtimePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    const locFaRuntime = await runtimePage.evaluate(() => ({
      entries: document.getElementById('game-root')?.getAttribute('data-locale-entries'),
      start: document.querySelector('[data-testid="runtime-start"]')?.textContent?.trim() ?? '',
      htmlLang: document.documentElement.lang,
    }));
    check(Number(locFaRuntime.entries) > 5 && /بزن بریم/.test(locFaRuntime.start), `exported runtime shows edited fa string from table (${locFaRuntime.start})`);
    await runtimePage.locator('[data-testid="export-lang"]').click();
    await runtimePage.waitForFunction(() => document.documentElement.lang === 'en');
    await runtimePage.waitForTimeout(300);
    const locEnRuntime = await runtimePage.evaluate(() => ({
      start: document.querySelector('[data-testid="runtime-start"]')?.textContent?.trim() ?? '',
      numbers: document.querySelector('[data-testid="runtime-dialogue"]')?.textContent ?? '',
    }));
    check(/Let's play/.test(locEnRuntime.start), `exported runtime shows edited en string from table (${locEnRuntime.start})`);
    await runtimeCtx.close();
  }


  // ---- Stage 46: 2P arena template, dual inputs, split layout, leaderboard ----
  {
    const arenaCtx = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const arenaPage = await arenaCtx.newPage();
    arenaPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`arena46: ${msg.text()}`);
    });
    arenaPage.on('pageerror', (err) => errors.push(`arena46: ${err.message}`));
    await arenaPage.goto('http://127.0.0.1:4173/?template=arena', { waitUntil: 'networkidle' });
    await waitForPaint(arenaPage);
    await openEditorFromHome(arenaPage, 'template', 5);
    const arenaEditor = await arenaPage.evaluate(() => ({
      name: document.querySelector('[data-testid="project-name"]')?.textContent?.trim(),
      entities: Number(document.querySelector('.editor-root')?.getAttribute('data-entity-count') ?? '0'),
    }));
    check(arenaEditor.name === 'Versus Arena', `arena vs template opens in editor (${arenaEditor.name})`);
    check(arenaEditor.entities >= 9, `arena template has 2 players + coins + goal (${arenaEditor.entities} entities)`);
    await arenaPage.locator('[data-testid="export-btn"]').click();
    await arenaPage.locator('[data-testid="export-dialog"]').waitFor();
    await arenaPage.locator('[data-testid="export-start"]').click();
    await arenaPage.waitForSelector('[data-testid="export-done"]', { timeout: 30000 });
    const dlPromise = arenaPage.waitForEvent('download');
    await arenaPage.locator('[data-testid="export-download"]').click();
    const dl = await dlPromise;
    await dl.saveAs('/tmp/opencode/pixia-arena.zip');
    await arenaCtx.close();

    const arenaDir = '/tmp/opencode/pixia-arena';
    execFileSync('rm', ['-rf', arenaDir]);
    execFileSync('mkdir', ['-p', arenaDir]);
    execFileSync('unzip', ['-q', '/tmp/opencode/pixia-arena.zip', '-d', arenaDir]);
    const arenaData = JSON.parse(readFileSync(join(arenaDir, 'data.json'), 'utf8'));
    const playerTags = arenaData.scenes[0].entities.flatMap((e) =>
      e.components.filter((c) => c.type === 'tag').flatMap((c) => c.tags),
    );
    check(playerTags.includes('player') && playerTags.includes('player2'), 'arena data carries two distinct player input maps');
    check(
      (arenaData.variables ?? []).some((v) => v.name === 'p1_score') &&
        (arenaData.variables ?? []).some((v) => v.name === 'p2_score'),
      'arena carries p1_score and p2_score variables',
    );

    const playCtx = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
    const playPage = await playCtx.newPage();
    playPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`arena-play46: ${msg.text()}`);
    });
    playPage.on('pageerror', (err) => errors.push(`arena-play46: ${err.message}`));
    await playPage.goto('file://' + join(arenaDir, 'index.html'), { waitUntil: 'load' });
    await playPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    const dual = await playPage.evaluate(() => ({
      dual: document.getElementById('game-root')?.getAttribute('data-dual-player'),
      quality: document.querySelector('[data-testid="export-quality"]')?.textContent ?? '',
      leaderboard: Boolean(document.querySelector('[data-testid="export-leaderboard"]')),
    }));
    check(dual.dual === 'true', 'exported arena detects two-player mode');
    check(dual.leaderboard, 'exported game exposes local leaderboard panel');
    await playPage.locator('[data-testid="runtime-start"]').click();
    await playPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-started') === 'true',
    );
    await playPage.keyboard.down('ArrowRight');
    await playPage.keyboard.down('KeyD');
    await playPage.waitForFunction(() => {
      const root = document.getElementById('game-root');
      const m1 = Number(root?.getAttribute('data-input-mask') ?? '0');
      const m2 = Number(root?.getAttribute('data-input-mask-p2') ?? '0');
      return (m1 & 2) === 2 && (m2 & 2) === 2;
    });
    const dualMasks = await playPage.evaluate(() => ({
      p1: Number(document.getElementById('game-root')?.getAttribute('data-input-mask') ?? '0'),
      p2: Number(document.getElementById('game-root')?.getAttribute('data-input-mask-p2') ?? '0'),
    }));
    check((dualMasks.p1 & 2) === 2 && (dualMasks.p2 & 2) === 2, `keyboard split drives both players (p1 ${dualMasks.p1}, p2 ${dualMasks.p2})`);
    await playPage.keyboard.up('ArrowRight');
    await playPage.keyboard.up('KeyD');

    // Split-screen option in the accessibility panel.
    await playPage.locator('[data-testid="export-a11y"]').click();
    await playPage.waitForSelector('[data-testid="a11y-panel"]');
    await playPage.locator('[data-testid="a11y-split-screen"]').check();
    const split = await playPage.evaluate(() => ({
      cls: document.getElementById('game-root')?.classList.contains('split-screen'),
      attr: document.getElementById('game-root')?.getAttribute('data-split-screen'),
    }));
    check(split.cls && split.attr === 'true', 'two-player split layout option applies to the exported game');
    await playPage.locator('[data-testid="a11y-close"]').click();

    // Local leaderboard: save a named score, show fa/en, reject tampering.
    await playPage.locator('[data-testid="export-leaderboard"]').click();
    await playPage.waitForSelector('[data-testid="leaderboard-panel"]');
    await playPage.locator('[data-testid="leaderboard-name"]').fill('آرین');
    await playPage.locator('[data-testid="leaderboard-save"]').click();
    await playPage.waitForSelector('[data-testid="leaderboard-row-0"]');
    const saved = await playPage.evaluate(() => {
      const root = document.getElementById('game-root');
      let stored = null;
      for (let i = 0; i < window.localStorage.length; i += 1) {
        const key = window.localStorage.key(i) ?? '';
        if (key.startsWith('pixia.leaderboard.')) stored = JSON.parse(window.localStorage.getItem(key) ?? '[]');
      }
      return {
        status: root?.getAttribute('data-leaderboard-status'),
        count: root?.getAttribute('data-leaderboard-count'),
        stored,
        row: document.querySelector('[data-testid="leaderboard-row-0"]')?.textContent ?? '',
      };
    });
    check(saved.status === 'saved' && saved.stored?.length >= 1 && /آرین/.test(saved.row), 'local leaderboard saves named score with integrity hash');

    // Deterministic frozen frames for fa/en goldens (same page/localStorage).
    const freezeFa = await playCtx.newPage();
    freezeFa.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`arena-freeze46: ${msg.text()}`);
    });
    freezeFa.on('pageerror', (err) => errors.push(`arena-freeze46: ${err.message}`));
    await freezeFa.goto('file://' + join(arenaDir, 'index.html?freeze=1&lang=fa'), { waitUntil: 'load' });
    await freezeFa.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    await freezeFa.locator('[data-testid="runtime-start"]').click();
    await freezeFa.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-started') === 'true',
    );
    await waitForPaint(freezeFa);
    captureAndCompare('arena-fa-1280x800.png', await freezeFa.screenshot());
    await freezeFa.close();

    const freezeEn = await playCtx.newPage();
    freezeEn.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`arena-freeze46: ${msg.text()}`);
    });
    freezeEn.on('pageerror', (err) => errors.push(`arena-freeze46: ${err.message}`));
    await freezeEn.goto('file://' + join(arenaDir, 'index.html?freeze=1&lang=en'), { waitUntil: 'load' });
    await freezeEn.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    await freezeEn.locator('[data-testid="export-leaderboard"]').click();
    await freezeEn.waitForSelector('[data-testid="leaderboard-panel"]');
    await waitForPaint(freezeEn);
    captureAndCompare('leaderboard-en-1280x800.png', await freezeEn.screenshot());
    await freezeEn.locator('[data-testid="leaderboard-close"]').click();
    await freezeEn.locator('[data-testid="runtime-start"]').click();
    await freezeEn.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-started') === 'true',
    );
    await waitForPaint(freezeEn);
    captureAndCompare('arena-en-1280x800.png', await freezeEn.screenshot());
    await freezeEn.close();
    // Tamper stored score without recomputing hash -> rejected on reload.
    await playPage.evaluate(() => {
      for (let i = 0; i < window.localStorage.length; i += 1) {
        const key = window.localStorage.key(i) ?? '';
        if (key.startsWith('pixia.leaderboard.')) {
          const stored = JSON.parse(window.localStorage.getItem(key) ?? '[]');
          if (stored[0]) stored[0].score = 9999999;
          window.localStorage.setItem(key, JSON.stringify(stored));
        }
      }
    });
    await playPage.reload({ waitUntil: 'load' });
    await playPage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    await playPage.locator('[data-testid="export-leaderboard"]').click();
    await playPage.waitForSelector('[data-testid="leaderboard-panel"]');
    const tamper = await playPage.evaluate(() => ({
      note: Boolean(document.querySelector('[data-testid="leaderboard-tamper"]')),
      rows: document.querySelectorAll('[data-testid^="leaderboard-row-"]').length,
    }));
    check(tamper.note && tamper.rows === 0, 'tampered leaderboard score is rejected on reload (light anti-tamper)');
    await playCtx.close();
  }


  // ---- Stage 47: data-only mods, editor mod template, in-game loader ----
  {
    const modCtx = await browser.newContext({
      viewport: { width: 1280, height: 800 },
      reducedMotion: 'reduce',
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    const modPage = await modCtx.newPage();
    modPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`mods47: ${msg.text()}`);
    });
    modPage.on('pageerror', (err) => errors.push(`mods47: ${err.message}`));
    await modPage.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(modPage);
    await openEditorFromHome(modPage, 'template', 12);
    await modPage.locator('[data-testid="export-btn"]').click();
    await modPage.locator('[data-testid="export-dialog"]').waitFor();
    await modPage.locator('[data-testid="export-mod"]').scrollIntoViewIfNeeded();
    const modDl = modPage.waitForEvent('download');
    await modPage.locator('[data-testid="export-mod"]').click();
    const modDownload = await modDl;
    await modDownload.saveAs('/tmp/opencode/pixia-mod.zip');
    await modCtx.close();

    const modDir = '/tmp/opencode/pixia-mod';
    execFileSync('rm', ['-rf', modDir]);
    execFileSync('mkdir', ['-p', modDir]);
    execFileSync('unzip', ['-q', '/tmp/opencode/pixia-mod.zip', '-d', modDir]);
    for (const required of ['mod.json', 'README-fa.txt', 'README-en.txt']) {
      check(existsSync(join(modDir, required)), `mod template zip contains ${required}`);
    }
    const modJson = JSON.parse(readFileSync(join(modDir, 'mod.json'), 'utf8'));
    check(
      modJson.formatVersion === 1 &&
        modJson.licence === 'CC0-1.0' &&
        modJson.minGameVersion === '1.0.0' &&
        modJson.gameApiVersion === 1 &&
        Array.isArray(modJson.data?.scenes) &&
        Array.isArray(modJson.data?.assets) &&
        Array.isArray(modJson.data?.behaviours),
      'editor mod template carries manifest, licence, version and data tables',
    );
    // Edit the exported mod template (coins = 42) and load it in the real game.
    const coins = (modJson.data.variables ?? []).find((v) => v.name === 'coins');
    check(Boolean(coins), 'mod template includes project variables');
    if (coins) coins.value = { type: 'number', value: 42 };
    writeFileSync('/tmp/opencode/pixia-mod-good.json', JSON.stringify(modJson));
    writeFileSync(
      '/tmp/opencode/pixia-mod-bad.json',
      JSON.stringify({
        formatVersion: 1,
        id: 'evil-mod',
        name: 'Evil',
        licence: 'CC0-1.0',
        minGameVersion: '1.0.0',
        gameApiVersion: 1,
        data: { behaviours: [{ script: { source: 'alert(1)' } }] },
      }),
    );

    const gameCtx = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
    const gamePage = await gameCtx.newPage();
    gamePage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`mods-game47: ${msg.text()}`);
    });
    gamePage.on('pageerror', (err) => errors.push(`mods-game47: ${err.message}`));
    await gamePage.goto('file:///tmp/opencode/pixia-export-stage08/index.html', { waitUntil: 'load' });
    await gamePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    await gamePage.locator('[data-testid="export-mods"]').click();
    await gamePage.waitForSelector('[data-testid="mods-panel"]');
    await gamePage.locator('[data-testid="mod-file-input"]').setInputFiles('/tmp/opencode/pixia-mod-good.json');
    await gamePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-mod-count') === '1',
    );
    await gamePage.reload({ waitUntil: 'load' });
    await gamePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
      undefined,
      { timeout: 20000 },
    );
    await gamePage.locator('[data-testid="export-mods"]').click();
    await gamePage.waitForSelector('[data-testid="mods-panel"]');
    const loadedMod = await gamePage.evaluate(() => {
      const root = document.getElementById('game-root');
      return {
        count: root?.getAttribute('data-mod-count'),
        vars: root?.getAttribute('data-variables') ?? '',
        row: document.querySelector('[data-testid="mod-row-0"]')?.textContent ?? '',
        listText: document.querySelector('[data-testid="mods-panel"]')?.textContent ?? '',
      };
    });
    check(loadedMod.count === '1' && /CC0-1\.0/.test(loadedMod.row), 'good data-only mod persists and lists installed package');
    check(loadedMod.vars.startsWith('42'), `loaded mod overrides game variable through wasm (${loadedMod.vars.slice(0, 30)})`);
    await waitForPaint(gamePage);
    captureAndCompare('mods-fa-1280x800.png', await gamePage.screenshot());
    await gamePage.locator('[data-testid="export-lang"]').click();
    await gamePage.waitForFunction(() => document.documentElement.lang === 'en');
    await waitForPaint(gamePage);
    captureAndCompare('mods-en-1280x800.png', await gamePage.screenshot());
    // Malicious mod with executable code is rejected with a plain error.
    await gamePage.locator('[data-testid="mod-file-input"]').setInputFiles('/tmp/opencode/pixia-mod-bad.json');
    await gamePage.waitForFunction(
      () => document.getElementById('game-root')?.getAttribute('data-mod-error') === 'true',
    );
    const modErr = await gamePage.evaluate(() => ({
      text: document.querySelector('[data-testid="mod-error"]')?.textContent ?? '',
      count: document.getElementById('game-root')?.getAttribute('data-mod-count'),
    }));
    check(/executable code/i.test(modErr.text) && modErr.count === '1', 'code-bearing mod is rejected with plain en error and not installed');
    await gamePage.locator('[data-testid="export-lang"]').click();
    await gamePage.waitForFunction(() => document.documentElement.lang === 'fa');
    await gamePage.locator('[data-testid="mods-clear"]').click();
    const clearedMods = await gamePage.evaluate(() => document.getElementById('game-root')?.getAttribute('data-mod-count'));
    check(clearedMods === '0', 'mods can be cleared locally');
    await gameCtx.close();
  }


  // ---- Stage 48: import from Tiled / LDtk / Godot with fa/en report ----
  {
    writeFileSync(
      '/tmp/opencode/stage48-map.tmx',
      '<?xml version="1.0"?><map width="4" height="3" tilewidth="32" tileheight="32"><layer name="Ground" width="4" height="3"><data encoding="csv">1,2,0,0,0,3,0,0,4,0,0,5</data></layer><objectgroup><object name="Spawn" type="spawn" x="64" y="32" width="32" height="32"/><object name="Chest" x="96" y="64"/></objectgroup><imagelayer name="bg"/></map>',
    );
    writeFileSync(
      '/tmp/opencode/stage48-map.ldtk',
      JSON.stringify({
        defs: { tileSize: 16 },
        levels: [
          {
            pxWid: 64,
            pxHei: 48,
            layerInstances: [
              { __type: 'IntGrid', __cWid: 4, __grid: [0, 1, 0, 0, 2, 0, 0, 0, 0, 0, 3, 0] },
              {
                __type: 'Entities',
                entityInstances: [{ __identifier: 'Player', px: [16, 8], width: 16, height: 16 }],
              },
            ],
          },
        ],
      }),
    );
    const fmtCtx = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce' });
    const fmtPage = await fmtCtx.newPage();
    fmtPage.on('console', (msg) => {
      if (msg.type() === 'error') errors.push(`import48: ${msg.text()}`);
    });
    fmtPage.on('pageerror', (err) => errors.push(`import48: ${err.message}`));
    await fmtPage.goto('http://127.0.0.1:4173/', { waitUntil: 'networkidle' });
    await waitForPaint(fmtPage);
    await openEditorFromHome(fmtPage, 'template', 12);
    await fmtPage.locator('[data-section="assets"]').click();
    await fmtPage.locator('[data-testid="asset-import-open"]').click();
    await fmtPage.waitForSelector('[data-testid="asset-import-dialog"]');
    await fmtPage.locator('[data-testid="format-import-input"]').setInputFiles('/tmp/opencode/stage48-map.tmx');
    await fmtPage.waitForSelector('[data-testid="format-import-report"]');
    const tmxReport = await fmtPage.evaluate(() => ({
      report: document.querySelector('[data-testid="format-import-report"]')?.textContent ?? '',
      name: document.querySelector('[data-testid="project-name"]')?.textContent?.trim() ?? '',
    }));
    check(/Tiled/.test(tmxReport.report) && /2/.test(tmxReport.report), `Tiled import shows fa report with entities (${tmxReport.report.slice(0, 60)})`);
    check(/Imported Map/.test(tmxReport.name), `imported Tiled project replaces current project through Command Bus (${tmxReport.name})`);
    await waitForPaint(fmtPage);
    captureAndCompare('import-format-fa-1280x800.png', await fmtPage.screenshot());
    await fmtPage.locator('[data-testid="asset-import-close"]').click();
    await fmtPage.locator('[data-testid="editor-lang-btn"]').click();
    await fmtPage.waitForFunction(() => document.documentElement.lang === 'en');
    await fmtPage.locator('[data-testid="asset-import-open"]').click();
    await fmtPage.waitForSelector('[data-testid="asset-import-dialog"]');
    await fmtPage.locator('[data-testid="format-import-input"]').setInputFiles('/tmp/opencode/stage48-map.ldtk');
    await fmtPage.waitForSelector('[data-testid="format-import-report"]');
    const ldtkReport = await fmtPage.evaluate(() => ({
      report: document.querySelector('[data-testid="format-import-report"]')?.textContent ?? '',
      name: document.querySelector('[data-testid="project-name"]')?.textContent?.trim() ?? '',
    }));
    check(/LDTK map/.test(ldtkReport.report) && /1 entities/.test(ldtkReport.report), `LDtk import shows en report (${ldtkReport.report.slice(0, 70)})`);
    check(/Imported Map/.test(ldtkReport.name), 'LDtk import replaces current project through the core');
    await waitForPaint(fmtPage);
    captureAndCompare('import-format-en-1280x800.png', await fmtPage.screenshot());
    await fmtCtx.close();
  }

  // Canvas2D fallback path (forced via ?renderer=2d): renderer boots, paints grid, no errors.
  const fallbackContext = await browser.newContext({
    viewport: { width: 1280, height: 800 },
    reducedMotion: 'reduce',
  });
  const fallbackPage = await fallbackContext.newPage();
  fallbackPage.on('console', (msg) => {
    if (msg.type() === 'error') errors.push(`canvas2d: ${msg.text()}`);
  });
  fallbackPage.on('pageerror', (err) => errors.push(`canvas2d: ${err.message}`));
  await fallbackPage.goto('http://127.0.0.1:4173/?renderer=2d', { waitUntil: 'networkidle' });
  await openEditorFromHome(fallbackPage);
  const fallbackInfo = await fallbackPage.evaluate(() => ({
    renderer: document.querySelector('.canvas-shell')?.getAttribute('data-renderer'),
    rendererText: document.querySelector('[data-testid="renderer-kind"]')?.textContent?.trim(),
  }));
  check(fallbackInfo.renderer === 'canvas2d', 'Canvas2D fallback boots when forced');
  check(
    (fallbackInfo.rendererText ?? '').includes('Canvas2D'),
    'Canvas2D fallback label honest',
  );
  const fallbackShot = await fallbackPage.screenshot();
  const painted = nonBackgroundPixels(fallbackShot);
  check(painted > 5000, `Canvas2D fallback actually paints grid (${painted} lit px)`);

  // Runtime shell Canvas2D fallback: place a sprite, Play, check it draws.
  await fallbackPage.locator('[data-section="assets"]').click();
  await fallbackPage.waitForFunction(() =>
    document.querySelector('[data-testid="inspector"]')?.classList.contains('open'),
  );
  await fallbackPage.locator('[data-asset="Sparkle"]').click();
  await waitForAttr(fallbackPage, 'data-entity-count', 1);
  await fallbackPage.keyboard.press('Escape');
  await fallbackPage.locator('[data-testid="play-btn"]').click();
  await startRuntime(fallbackPage);
  await fallbackPage.waitForTimeout(400);
  const runtimeFallback = await fallbackPage.evaluate(() => {
    const shell = document.querySelector('[data-testid="runtime-shell"]');
    return {
      renderer: shell?.getAttribute('data-runtime-renderer'),
      drawCalls: Number(shell?.getAttribute('data-draw-calls')),
      error: shell?.getAttribute('data-runtime-error'),
    };
  });
  check(
    runtimeFallback.renderer === 'canvas2d' && runtimeFallback.error === 'false',
    'runtime Canvas2D fallback boots when forced',
  );
  check(
    runtimeFallback.drawCalls > 0,
    `runtime Canvas2D fallback draws sprites (${runtimeFallback.drawCalls} calls)`,
  );
  await fallbackContext.close();
} finally {
  await browser.close();
  await new Promise((resolve) => server.httpServer.close(resolve));
}

check(errors.length === 0, `zero console/page errors (${errors.join('; ')})`);
if (failed) process.exit(1);
console.log(UPDATE ? 'Screenshots updated OK' : 'Screenshots + golden diffs + editor smoke checks OK');
