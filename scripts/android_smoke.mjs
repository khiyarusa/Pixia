#!/usr/bin/env node
// Stage 41 headless smoke: boot the Android bundle's HTML5 core in phone
// viewport with touch enabled, verify overlay controls, multi-touch move+jump
// simultaneously, low tier default, safe-area orientation and zero errors.
import { createRequire } from 'node:module';
import { join } from 'node:path';
const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { chromium } = require('@playwright/test');
const dir = process.argv[2] ?? '/tmp/opencode/pixia-android-sample';
const browser = await chromium.launch();
const context = await browser.newContext({
  viewport: { width: 844, height: 390 },
  hasTouch: true,
  isMobile: true,
  deviceScaleFactor: 2,
});
const page = await context.newPage();
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
await page.goto('file://' + join(dir, 'android-bundle/game/index.html') + '?touch=1', { waitUntil: 'load' });
await page.waitForFunction(
  () => document.getElementById('game-root')?.getAttribute('data-export-ready') === 'true',
  undefined,
  { timeout: 20000 },
);
const start = page.locator('[data-testid="runtime-start"]');
if (await start.count()) await start.click();
await page.waitForFunction(() => document.getElementById('game-root')?.getAttribute('data-touch-visible') === 'true');
const info = await page.evaluate(() => {
  const root = document.getElementById('game-root');
  return {
    ready: root?.getAttribute('data-export-ready'),
    touchEnabled: root?.getAttribute('data-touch-enabled'),
    controls: root?.getAttribute('data-touch-controls'),
    quality: root?.getAttribute('data-quality'),
    orientation: root?.getAttribute('data-orientation'),
    safeArea: root?.getAttribute('data-safe-area'),
    visible: root?.getAttribute('data-touch-visible'),
    overlay: !!document.querySelector('[data-testid="touch-controls"]'),
    buttons: document.querySelectorAll('.touch-control').length,
  };
});
console.log('android smoke:', JSON.stringify(info), 'errors:', errors.length);
if (info.ready !== 'true' || info.touchEnabled !== 'true' || !info.overlay || info.visible !== 'true') {
  console.error('touch overlay failed to boot');
  process.exit(1);
}
if (info.buttons < 4 || info.quality !== 'low' || info.orientation !== 'landscape' || info.safeArea !== '16') {
  console.error('mobile settings defaults wrong');
  process.exit(1);
}
// Multi-touch: hold joystick pointer 1 while pressing jump pointer 2.
const stick = page.locator('[data-testid="touch-move"]');
const jump = page.locator('[data-testid="touch-jump"]');
const sbox = await stick.boundingBox();
const jbox = await jump.boundingBox();
if (!sbox || !jbox) { console.error('missing touch controls'); process.exit(1); }
const before = await page.evaluate(() => Number(document.getElementById('game-root')?.getAttribute('data-tick') || 0));
await page.evaluate(({ sbox, jbox }) => {
  const root = document.getElementById('game-root');
  const fire = (el, type, id, x, y) => el.dispatchEvent(new PointerEvent(type, {
    bubbles: true, cancelable: true, pointerId: id, pointerType: 'touch', isPrimary: id === 1,
    clientX: x, clientY: y, buttons: 1,
  }));
  const s = root.querySelector('[data-testid="touch-move"]');
  const j = root.querySelector('[data-testid="touch-jump"]');
  const scx = sbox.x + sbox.width * 0.85, scy = sbox.y + sbox.height / 2;
  fire(s, 'pointerdown', 1, sbox.x + sbox.width / 2, sbox.y + sbox.height / 2);
  fire(s, 'pointermove', 1, scx, scy);
  fire(j, 'pointerdown', 2, jbox.x + jbox.width / 2, jbox.y + jbox.height / 2);
}, { sbox, jbox });
await page.waitForTimeout(450);
const during = await page.evaluate(() => {
  const root = document.getElementById('game-root');
  return {
    move: root?.getAttribute('data-touch-move'),
    active: root?.getAttribute('data-touch-active'),
    tick: Number(root?.getAttribute('data-tick') || 0),
  };
});
await page.evaluate(() => {
  const root = document.getElementById('game-root');
  for (const [key, id] of [['touch-move', 1], ['touch-jump', 2]]) {
    const el = root.querySelector(`[data-testid="${key}"]`);
    el.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, cancelable: true, pointerId: id, pointerType: 'touch' }));
  }
});
console.log('multi-touch:', JSON.stringify({ before, during }), 'errors:', errors.length);
if (!during.move || !/^0\.[3-9]|^1\./.test(during.move.split(',')[0] ?? '')) {
  console.error('joystick move not active:', during.move);
  process.exit(1);
}
if (during.active !== 'jump') { console.error('jump not active with stick held:', during.active); process.exit(1); }
if (during.tick <= before) { console.error('simulation did not advance with touch'); process.exit(1); }
if (errors.length) { console.error(errors.join('\n')); process.exit(1); }
await browser.close();
console.log('android smoke OK');
