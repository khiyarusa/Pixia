#!/usr/bin/env node
// Generates original Pixia CC0 pixel-art sprites + chiptune SFX for the
// stage 07 sample platformer. Deterministic; committed outputs live under
// assets-cc0/pixia-original/ with the licence record in assets-cc0/SOURCE.md.
import { createRequire } from 'node:module';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const require = createRequire(new URL('../tools/devtools/package.json', import.meta.url));
const { PNG } = require('pngjs');

const root = process.cwd();
const spritesDir = join(root, 'assets-cc0/pixia-original/sprites');
const audioDir = join(root, 'assets-cc0/pixia-original/audio');
mkdirSync(spritesDir, { recursive: true });
mkdirSync(audioDir, { recursive: true });

function makeImage(width, height) {
  const png = new PNG({ width, height });
  png.data.fill(0);
  return png;
}

function rect(png, x, y, w, h, hex) {
  const r = Number.parseInt(hex.slice(1, 3), 16);
  const g = Number.parseInt(hex.slice(3, 5), 16);
  const b = Number.parseInt(hex.slice(5, 7), 16);
  for (let py = Math.max(0, y); py < Math.min(png.height, y + h); py += 1) {
    for (let px = Math.max(0, x); px < Math.min(png.width, x + w); px += 1) {
      const o = (py * png.width + px) * 4;
      png.data[o] = r;
      png.data[o + 1] = g;
      png.data[o + 2] = b;
      png.data[o + 3] = 255;
    }
  }
}

function drawHero(png, ox, frame) {
  const bob = frame === 1 || frame === 2 ? 1 : 0;
  // shadow + boots
  rect(png, ox + 4, 29, 24, 2, '#10131c');
  const legOffset = frame === 1 ? -2 : frame === 2 ? 2 : 0;
  rect(png, ox + 8 + legOffset, 25, 6, 5, '#3d6fb8');
  rect(png, ox + 18 - legOffset, 25, 6, 5, '#3d6fb8');
  // body + belt
  rect(png, ox + 6, 15 + bob, 20, 11, '#4da3ff');
  rect(png, ox + 6, 21 + bob, 20, 2, '#f2b33d');
  // arms
  if (frame === 3) {
    rect(png, ox + 1, 11, 5, 7, '#4da3ff');
    rect(png, ox + 26, 11, 5, 7, '#4da3ff');
  } else if (frame === 4) {
    rect(png, ox + 1, 19, 5, 6, '#4da3ff');
    rect(png, ox + 26, 19, 5, 6, '#4da3ff');
  } else {
    rect(png, ox + 2, 17 + bob, 4, 8, '#4da3ff');
    rect(png, ox + 26, 17 + bob, 4, 8, '#4da3ff');
  }
  // helmet + face
  rect(png, ox + 7, 4 + bob, 18, 12, '#dfe8ff');
  rect(png, ox + 10, 7 + bob, 12, 6, '#141824');
  rect(png, ox + 13, 9 + bob, 2, 2, '#7df2c7');
  rect(png, ox + 18, 9 + bob, 2, 2, '#7df2c7');
  rect(png, ox + 11, 2 + bob, 10, 3, '#ffb020');
}

const hero = makeImage(160, 32);
for (let frame = 0; frame < 5; frame += 1) drawHero(hero, frame * 32, frame);
writeFileSync(join(spritesDir, 'hero-sheet.png'), PNG.sync.write(hero));

function drawSlime(png, ox, frame) {
  const squash = frame === 0 ? 0 : 2;
  rect(png, ox + 3, 12 + squash, 26, 14 - squash, '#7c4dff');
  rect(png, ox + 5, 10 + squash, 22, 4, '#a27cff');
  rect(png, ox + 7, 29, 18, 2, '#10131c');
  rect(png, ox + 9, 16 + squash, 4, 4, '#ffffff');
  rect(png, ox + 19, 16 + squash, 4, 4, '#ffffff');
  rect(png, ox + 11, 18 + squash, 2, 2, '#16121f');
  rect(png, ox + 21, 18 + squash, 2, 2, '#16121f');
  rect(png, ox + 14, 23 + squash, 4, 2, '#2d1a5c');
}
const enemy = makeImage(64, 32);
drawSlime(enemy, 0, 0);
drawSlime(enemy, 32, 1);
writeFileSync(join(spritesDir, 'enemy-sheet.png'), PNG.sync.write(enemy));

function flag(png, color, pole) {
  rect(png, 6, 4, 3, 42, '#d9e0f0');
  rect(png, 4, 43, 12, 3, '#5d6a85');
  rect(png, 9, 5, 19, 14, color);
  rect(png, 9, 11, 13, 3, '#ffffff');
  rect(png, 9, 5, 19, 2, pole);
}
const goal = makeImage(32, 48);
flag(goal, '#3ecf6e', '#a6ffc4');
writeFileSync(join(spritesDir, 'goal-flag.png'), PNG.sync.write(goal));
const checkpoint = makeImage(32, 48);
flag(checkpoint, '#4da3ff', '#b9dcff');
writeFileSync(join(spritesDir, 'checkpoint-flag.png'), PNG.sync.write(checkpoint));

const heart = makeImage(16, 16);
rect(heart, 3, 4, 4, 4, '#ff5d7a');
rect(heart, 9, 4, 4, 4, '#ff5d7a');
rect(heart, 2, 7, 12, 4, '#ff5d7a');
rect(heart, 4, 11, 8, 2, '#d93b5c');
rect(heart, 6, 13, 4, 1, '#d93b5c');
rect(heart, 4, 5, 2, 2, '#ffd0da');
writeFileSync(join(spritesDir, 'heart.png'), PNG.sync.write(heart));

const coin = makeImage(16, 16);
rect(coin, 5, 2, 6, 2, '#ffd95a');
rect(coin, 4, 4, 8, 8, '#ffb020');
rect(coin, 5, 12, 6, 2, '#d98418');
rect(coin, 6, 4, 2, 4, '#fff3b0');
writeFileSync(join(spritesDir, 'coin.png'), PNG.sync.write(coin));

// Layered sky backdrop (480x270) scrolled with parallax in the runtime.
const bg = makeImage(480, 270);
for (let y = 0; y < 270; y += 1) {
  const t = y / 270;
  const r = Math.round(22 + 18 * t);
  const g = Math.round(34 + 28 * t);
  const b = Math.round(62 + 44 * t);
  for (let x = 0; x < 480; x += 1) {
    const o = (y * 480 + x) * 4;
    bg.data[o] = r;
    bg.data[o + 1] = g;
    bg.data[o + 2] = b;
    bg.data[o + 3] = 255;
  }
}
for (let i = 0; i < 60; i += 1) {
  const sx = (i * 97 + 23) % 480;
  const sy = (i * 53 + 11) % 150;
  rect(bg, sx, sy, 2, 2, i % 3 === 0 ? '#cfe3ff' : '#8fa8d6');
}
for (let x = 0; x < 480; x += 1) {
  const h = Math.round(150 + 24 * Math.sin(x / 47) + 12 * Math.sin(x / 17 + 1));
  for (let y = h; y < 270; y += 1) rect(bg, x, y, 1, 1, y < h + 12 ? '#2c5176' : '#233f5e');
}
for (let x = 0; x < 480; x += 1) {
  const h = Math.round(205 + 16 * Math.sin(x / 29 + 2.1));
  for (let y = h; y < 270; y += 1) rect(bg, x, y, 1, 1, y < h + 6 ? '#3b6b6f' : '#24474d');
}
for (const [cx, cy, w] of [[70, 54, 44], [250, 38, 58], [390, 68, 38]]) {
  rect(bg, cx, cy, w, 12, '#9db4d9');
  rect(bg, cx + 8, cy - 7, w - 18, 10, '#b7c8e4');
  rect(bg, cx - 6, cy + 8, w + 12, 5, '#859dc2');
}
writeFileSync(join(spritesDir, 'background.png'), PNG.sync.write(bg));

// ---- Chiptune WAV synthesis (original Pixia CC0) ----
const SAMPLE_RATE = 22050;
function encodeWav(samples) {
  const data = Buffer.alloc(samples.length * 2);
  for (let i = 0; i < samples.length; i += 1) {
    const s = Math.max(-1, Math.min(1, samples[i]));
    data.writeInt16LE(Math.round(s * 32767), i * 2);
  }
  const header = Buffer.alloc(44);
  header.write('RIFF', 0);
  header.writeUInt32LE(36 + data.length, 4);
  header.write('WAVEfmt ', 8);
  header.writeUInt32LE(16, 16);
  header.writeUInt16LE(1, 20);
  header.writeUInt16LE(1, 22);
  header.writeUInt32LE(SAMPLE_RATE, 24);
  header.writeUInt32LE(SAMPLE_RATE * 2, 28);
  header.writeUInt16LE(2, 32);
  header.writeUInt16LE(16, 34);
  header.write('data', 36);
  header.writeUInt32LE(data.length, 40);
  return Buffer.concat([header, data]);
}

function tone(segments, totalSeconds, wave = 'square', volume = 0.22) {
  const total = Math.round(totalSeconds * SAMPLE_RATE);
  const out = new Float32Array(total);
  let cursor = 0;
  for (const [freq, seconds, slideTo = freq] of segments) {
    const count = Math.round(seconds * SAMPLE_RATE);
    let phase = 0;
    for (let i = 0; i < count && cursor < total; i += 1, cursor += 1) {
      const t = i / count;
      const f = freq + (slideTo - freq) * t;
      phase += (2 * Math.PI * f) / SAMPLE_RATE;
      const p = (phase / (2 * Math.PI)) % 1;
      const raw = wave === 'square' ? (p < 0.5 ? 1 : -1) : Math.sin(phase);
      const env = Math.min(1, i / 160) * Math.max(0, 1 - t * 0.85);
      out[cursor] = raw * env * volume;
    }
  }
  return out;
}

writeFileSync(
  join(audioDir, 'jump.wav'),
  encodeWav(tone([[360, 0.08, 520], [520, 0.09, 720]], 0.17, 'square', 0.2)),
);
writeFileSync(
  join(audioDir, 'coin.wav'),
  encodeWav(tone([[880, 0.06], [1320, 0.09]], 0.15, 'square', 0.2)),
);
writeFileSync(
  join(audioDir, 'hurt.wav'),
  encodeWav(tone([[240, 0.09, 180], [180, 0.11, 100]], 0.2, 'sawtooth', 0.2)),
);
writeFileSync(
  join(audioDir, 'checkpoint.wav'),
  encodeWav(tone([[660, 0.07], [880, 0.11]], 0.18, 'triangle', 0.24)),
);
writeFileSync(
  join(audioDir, 'win.wav'),
  encodeWav(
    tone(
      [
        [523, 0.11],
        [659, 0.11],
        [784, 0.11],
        [1047, 0.26],
      ],
      0.59,
      'square',
      0.2,
    ),
  ),
);

// 3.2s loop: simple bass + melody pattern.
const musicSeconds = 3.2;
const music = tone(
  [
    [261.63, 0.4],
    [329.63, 0.4],
    [392, 0.4],
    [329.63, 0.4],
    [293.66, 0.4],
    [349.23, 0.4],
    [440, 0.4],
    [349.23, 0.4],
  ],
  3.2,
  'triangle',
  0.11,
);
const bass = tone(
  [
    [130.81, 0.8],
    [130.81, 0.8],
    [146.83, 0.8],
    [146.83, 0.8],
  ],
  3.2,
  'square',
  0.05,
);
for (let i = 0; i < music.length; i += 1) music[i] += bass[i] ?? 0;
writeFileSync(join(audioDir, 'music.wav'), encodeWav(music));

// Stage 16: shorter, brighter level-2 loop so scene music crossfades between
// levels. Original Pixia work (CC0), same deterministic generator.
const level2 = tone(
  [
    [392, 0.16],
    [523.25, 0.16],
    [659.25, 0.16],
    [523.25, 0.16],
    [440, 0.16],
    [587.33, 0.16],
    [698.46, 0.16],
    [587.33, 0.16],
  ],
  1.28,
  'square',
  0.08,
);
const level2Bass = tone(
  [
    [196, 0.32],
    [196, 0.32],
    [220, 0.32],
    [220, 0.32],
  ],
  1.28,
  'triangle',
  0.09,
);
for (let i = 0; i < level2.length; i += 1) level2[i] += level2Bass[i] ?? 0;
writeFileSync(join(audioDir, 'level2.wav'), encodeWav(level2));

// Stage 22: puzzle template tiles + crate. Original Pixia work (CC0).
const pzTarget = makeImage(32, 32);
rect(pzTarget, 2, 2, 28, 28, '#203044');
rect(pzTarget, 5, 5, 22, 22, '#ffd24a');
rect(pzTarget, 9, 9, 14, 14, '#203044');
rect(pzTarget, 12, 12, 8, 8, '#ffd24a');
rect(pzTarget, 15, 15, 2, 2, '#203044');
writeFileSync(join(spritesDir, 'puzzle-target.png'), PNG.sync.write(pzTarget));

const pzSwitch = makeImage(32, 32);
rect(pzSwitch, 3, 6, 26, 22, '#1f4f5c');
rect(pzSwitch, 6, 9, 20, 16, '#38d6c4');
rect(pzSwitch, 10, 4, 12, 5, '#7af5e6');
rect(pzSwitch, 12, 20, 8, 4, '#1f4f5c');
writeFileSync(join(spritesDir, 'puzzle-switch.png'), PNG.sync.write(pzSwitch));

const pzCrate = makeImage(32, 32);
rect(pzCrate, 2, 2, 28, 28, '#6b3f1d');
rect(pzCrate, 4, 4, 24, 24, '#b2763a');
rect(pzCrate, 4, 4, 24, 3, '#d39a58');
rect(pzCrate, 4, 25, 24, 3, '#8a5326');
rect(pzCrate, 13, 4, 6, 24, '#8a5326');
rect(pzCrate, 4, 13, 24, 6, '#8a5326');
writeFileSync(join(spritesDir, 'puzzle-crate.png'), PNG.sync.write(pzCrate));

// Stage 20: top-down adventure template art. Original Pixia work (CC0).
const tdFloor = makeImage(32, 32);
rect(tdFloor, 0, 0, 32, 32, '#1d3b32');
rect(tdFloor, 0, 0, 32, 2, '#275146');
rect(tdFloor, 0, 0, 2, 32, '#234a3e');
rect(tdFloor, 14, 16, 4, 4, '#244c40');
rect(tdFloor, 5, 6, 2, 2, '#2c5a4c');
rect(tdFloor, 25, 24, 2, 2, '#2c5a4c');
writeFileSync(join(spritesDir, 'topdown-floor.png'), PNG.sync.write(tdFloor));

const tdWall = makeImage(32, 32);
rect(tdWall, 0, 0, 32, 32, '#4a5266');
rect(tdWall, 0, 0, 32, 3, '#6b7590');
rect(tdWall, 0, 15, 32, 2, '#2f3545');
rect(tdWall, 15, 0, 2, 15, '#2f3545');
rect(tdWall, 7, 17, 2, 15, '#2f3545');
rect(tdWall, 23, 17, 2, 15, '#2f3545');
rect(tdWall, 2, 19, 4, 2, '#5b657e');
rect(tdWall, 18, 5, 4, 2, '#5b657e');
writeFileSync(join(spritesDir, 'topdown-wall.png'), PNG.sync.write(tdWall));

const tdDoor = makeImage(32, 32);
rect(tdDoor, 2, 1, 28, 31, '#6b3f1d');
rect(tdDoor, 4, 3, 24, 27, '#8a5326');
rect(tdDoor, 8, 6, 16, 9, '#a36630');
rect(tdDoor, 8, 18, 16, 9, '#a36630');
rect(tdDoor, 20, 13, 4, 4, '#ffd24a');
rect(tdDoor, 13, 12, 6, 8, '#ffd24a');
rect(tdDoor, 15, 15, 2, 4, '#1b1b22');
writeFileSync(join(spritesDir, 'topdown-door.png'), PNG.sync.write(tdDoor));

const tdKey = makeImage(32, 32);
rect(tdKey, 5, 10, 12, 12, '#ffd24a');
rect(tdKey, 8, 13, 6, 6, '#1b2430');
rect(tdKey, 17, 14, 11, 4, '#ffd24a');
rect(tdKey, 23, 18, 3, 6, '#ffd24a');
rect(tdKey, 27, 18, 2, 4, '#ffd24a');
writeFileSync(join(spritesDir, 'topdown-key.png'), PNG.sync.write(tdKey));

const tdTreasure = makeImage(32, 32);
rect(tdTreasure, 3, 10, 26, 19, '#7a4a22');
rect(tdTreasure, 3, 10, 26, 6, '#a86832');
rect(tdTreasure, 3, 16, 26, 2, '#ffd24a');
rect(tdTreasure, 14, 16, 4, 6, '#ffd24a');
rect(tdTreasure, 5, 19, 22, 8, '#8c5528');
rect(tdTreasure, 15, 10, 2, 19, '#5c3518');
rect(tdTreasure, 12, 6, 8, 4, '#ffd24a');
writeFileSync(join(spritesDir, 'topdown-treasure.png'), PNG.sync.write(tdTreasure));

const tdBullet = makeImage(16, 16);
rect(tdBullet, 4, 2, 8, 12, '#ff7a3d');
rect(tdBullet, 2, 4, 12, 8, '#ff7a3d');
rect(tdBullet, 5, 5, 6, 6, '#ffe08a');
writeFileSync(join(spritesDir, 'topdown-bullet.png'), PNG.sync.write(tdBullet));

// Stage 23: arena shooter original sprites (boss + weapon pickup). CC0.
const shBoss = makeImage(32, 32);
rect(shBoss, 5, 4, 22, 24, '#4a1f5c');
rect(shBoss, 8, 7, 16, 18, '#7c3396');
rect(shBoss, 4, 8, 4, 8, '#d14a7a');
rect(shBoss, 24, 8, 4, 8, '#d14a7a');
rect(shBoss, 10, 11, 5, 5, '#ffd24a');
rect(shBoss, 17, 11, 5, 5, '#ffd24a');
rect(shBoss, 12, 19, 8, 4, '#2a1036');
rect(shBoss, 14, 2, 4, 3, '#d14a7a');
writeFileSync(join(spritesDir, 'shooter-boss.png'), PNG.sync.write(shBoss));

const shWeapon = makeImage(24, 24);
rect(shWeapon, 6, 2, 12, 20, '#4da3ff');
rect(shWeapon, 2, 6, 20, 12, '#4da3ff');
rect(shWeapon, 7, 7, 10, 10, '#d6f0ff');
rect(shWeapon, 10, 10, 4, 4, '#4da3ff');
writeFileSync(join(spritesDir, 'shooter-weapon.png'), PNG.sync.write(shWeapon));

// Stage 24: platformer depth tiles + platform sprites. Original Pixia (CC0).
const pSpring = makeImage(32, 32);
rect(pSpring, 3, 20, 26, 8, '#56617a');
rect(pSpring, 6, 8, 20, 12, '#38d67a');
rect(pSpring, 9, 4, 14, 5, '#7af5a6');
rect(pSpring, 12, 22, 8, 3, '#ffd24a');
writeFileSync(join(spritesDir, 'tile-spring.png'), PNG.sync.write(pSpring));

const pWater = makeImage(32, 32);
rect(pWater, 0, 0, 32, 32, '#1d5c8a');
rect(pWater, 0, 6, 32, 3, '#3a8fc4');
rect(pWater, 0, 18, 32, 3, '#2f7fb2');
rect(pWater, 6, 12, 10, 2, '#7cc8ef');
rect(pWater, 18, 25, 10, 2, '#7cc8ef');
writeFileSync(join(spritesDir, 'tile-water.png'), PNG.sync.write(pWater));

const pLadder = makeImage(32, 32);
rect(pLadder, 5, 0, 5, 32, '#9c6a3a');
rect(pLadder, 22, 0, 5, 32, '#9c6a3a');
rect(pLadder, 5, 7, 22, 4, '#c98d54');
rect(pLadder, 5, 20, 22, 4, '#c98d54');
writeFileSync(join(spritesDir, 'tile-ladder.png'), PNG.sync.write(pLadder));

const pSlope = makeImage(32, 32);
rect(pSlope, 0, 24, 32, 8, '#3f7a46');
rect(pSlope, 6, 16, 26, 8, '#4f9257');
rect(pSlope, 14, 8, 18, 8, '#5fa966');
rect(pSlope, 22, 0, 10, 8, '#6fbc74');
writeFileSync(join(spritesDir, 'tile-slope.png'), PNG.sync.write(pSlope));

const pPlatform = makeImage(32, 16);
rect(pPlatform, 0, 0, 32, 16, '#2a4b5c');
rect(pPlatform, 0, 0, 32, 4, '#58b8d6');
rect(pPlatform, 0, 11, 32, 5, '#1b3442');
rect(pPlatform, 4, 6, 4, 4, '#ffd24a');
rect(pPlatform, 24, 6, 4, 4, '#ffd24a');
writeFileSync(join(spritesDir, 'platform.png'), PNG.sync.write(pPlatform));

const pCrumble = makeImage(32, 16);
rect(pCrumble, 0, 0, 32, 16, '#6b4a2a');
rect(pCrumble, 0, 0, 32, 4, '#c98d54');
rect(pCrumble, 12, 4, 2, 12, '#3e2814');
rect(pCrumble, 20, 0, 2, 9, '#3e2814');
rect(pCrumble, 5, 8, 5, 2, '#3e2814');
writeFileSync(join(spritesDir, 'crumble.png'), PNG.sync.write(pCrumble));

console.log('Sample assets generated: sprites + wav clips under assets-cc0/pixia-original/');
