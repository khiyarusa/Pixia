# Downloaded CC0 starter art — source and licence record

Downloaded 2026-12-25 by Moz (owner directive: download useful free tools/
assets). Art is CC0; the starter-kit code is MIT and is **not** shipped here
(only sprites + licence text).

| Field | Value |
|-------|-------|
| Pack | Kenney Starter Kit Match-3 sprites (tiles, gems, particles, cursors, background) |
| Source | https://github.com/KenneyNL/Starter-Kit-Match-3 |
| Commit | 4ddb3d2a50cbf247c79cafe9e7884d7d8f99c012 (2026-08-22) |
| Art licence | CC0 1.0 (public domain) — Kenney states all asset-page packs are CC0, free for commercial use, no attribution required (kenney.nl) |
| Code licence | MIT (see LICENSE-MIT-code.txt; code not vendored) |
| Files | 19 files, 436 KB under `kenney-match3/sprites/` |
| Use in Pixia | Seed art for slice sample game + editor tray; stage 11/51 expand library pack-by-pack with same record discipline |

Every future library asset gets a record like this (docs/06). No asset
without a complete record ships in Pixia or its templates.

## Original Pixia slice art + audio (stage 07, 2026-12-26)

| Field | Value |
|-------|-------|
| Pack | Pixia original pixel art (hero/enemy/goal/checkpoint/heart/coin/background) + chiptune SFX/music |
| Source | generated in-repo by `scripts/generate_sample_assets.mjs` (original work) |
| Licence | CC0-1.0 (original Pixia work dedicated to public domain) |
| Files | `pixia-original/sprites/hero-sheet.png` (5 frames), `enemy-sheet.png` (2), `goal-flag.png`, `checkpoint-flag.png`, `heart.png`, `coin.png`, `background.png`; `pixia-original/audio/{jump,coin,hurt,checkpoint,win,music}.wav`, plus stage 16 `level2.wav` (1.28 s brighter crossfade loop; same generator) |
| Use in Pixia | Stage 07 platformer template hero animation, enemy, flags, hearts, coins, parallax backdrop, SFX + looping music; stage 16 scene music crossfade (level 1 `music.wav` -> level 2 `level2.wav`) |

## Original Pixia platformer depth art (stage 24, 2026-12-29)

| Field | Value |
|-------|-------|
| Pack | Pixia original platformer depth tiles + moving/crumbling platforms |
| Source | generated in-repo by `scripts/generate_sample_assets.mjs` (original work) |
| Licence | CC0-1.0 (original Pixia work dedicated to public domain) |
| Files | `pixia-original/sprites/{tile-spring,tile-water,tile-ladder,tile-slope,platform,crumble}.png` |
| Use in Pixia | Stage 24 platformer template Level 3 (tiles 10..14 spring/water/ladder/slopes, moving/crumbling platform sprites) |

## Original Pixia shooter template art (stage 23, 2026-12-28)

| Field | Value |
|-------|-------|
| Pack | Pixia original arena-shooter sprites (boss, weapon pickup) |
| Source | generated in-repo by `scripts/generate_sample_assets.mjs` (original work) |
| Licence | CC0-1.0 (original Pixia work dedicated to public domain) |
| Files | `pixia-original/sprites/{shooter-boss,shooter-weapon}.png` |
| Use in Pixia | Stage 23 arena shooter template (boss sprite, weapon-upgrade pickup; reuses CC0 original hero/enemy/bullet/heart tiles with existing records) |

## Original Pixia puzzle template art (stage 22, 2026-12-27)

| Field | Value |
|-------|-------|
| Pack | Pixia original puzzle template tiles (target, switch, crate) |
| Source | generated in-repo by `scripts/generate_sample_assets.mjs` (original work) |
| Licence | CC0-1.0 (original Pixia work dedicated to public domain) |
| Files | `pixia-original/sprites/{puzzle-target,puzzle-switch,puzzle-crate}.png` |
| Use in Pixia | Stage 22 puzzle template (target/switch tiles 8/9, pushable crate sprite) |

## Original Pixia top-down template art (stage 20, 2026-12-27)

| Field | Value |
|-------|-------|
| Pack | Pixia original top-down template sprites (floor, wall, door, key, treasure, bullet) |
| Source | generated in-repo by `scripts/generate_sample_assets.mjs` (original work) |
| Licence | CC0-1.0 (original Pixia work dedicated to public domain) |
| Files | `pixia-original/sprites/{topdown-floor,topdown-wall,topdown-door,topdown-key,topdown-treasure,topdown-bullet}.png` |
| Use in Pixia | Stage 20 top-down adventure template (tile floor/wall/door, key collectible, treasure goal, enemy projectile) |

## Original Pixia built-in SFX synth presets (stage 16, 2026-12-27)

| Field | Value |
|-------|-------|
| Pack | 10 deterministic SFX synth presets (jump, coin, hit, explosion, powerup, laser, click, step, checkpoint, select) |
| Source | Rust crate `crates/pixia-audio` (`render_wav`) compiled to `pixia_audio.wasm`; rendered on demand in the editor |
| Licence | CC0-1.0 (original Pixia work dedicated to public domain) |
| Files | No committed binaries: users render pitch/length variants to WAV and add them to their project (exported with the project's licence record) |
| Use in Pixia | Stage 16 Sound panel synth: preview waveform, render deterministic WAV via Rust, add to project through the Command Bus |

Existing CC0 sound/music files in `pixia-original/audio/` are the built-in sound library (jump, coin, hurt, checkpoint, win, music, level2) and are listed with their licence in the project asset tray.

Bundle note (stage 16): `kenney-match3/sprites/backgrounds/background.png` is re-encoded as a lossless 256-colour PNG (pixel-identical, 347 KB -> 150 KB) to keep the editor dist under the docs/10 6 MB budget; CC0 source unchanged.

## Stage 29 gallery captures

`src/assets/gallery/*.png` and `*.webm` are original Pixia captures of the CC0 template games (recorded by `scripts/capture_gallery.mjs` from the real built preview). Licence: CC0-1.0, source: Original Pixia work.
