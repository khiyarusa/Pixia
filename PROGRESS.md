# PROGRESS — Pixia evidence ledger

A stage counts as done only with: pushed commit + green CI + evidence entry
here (+ screenshots for visual stages). Newest first.

## Stage 00 — Repo, CI and toolchain pins (2026-12-26)

- Commit `173298e` (pushed to `main`); CI run `51852498243` green:
  docs check, rust fmt/clippy `-D warnings`/workspace tests/wasm32 check,
  frontend typecheck (0 errors, 0 warnings) + 8 Vitest tests + build +
  bundle budget + Playwright headless Chromium screenshots.
- Toolchain pinned exactly (recorded in `docs/08`): Rust 1.101.0
  (`rust-toolchain.toml`, rustfmt/clippy/wasm32 target), Tauri `2.13.1` +
  `tauri-build 2.8.1` + CLI `2.13.1` + API `2.13.0`, Svelte `5.63.0`,
  TypeScript `7.1.2`, Vite `8.4.6`, Vitest `5.1.2`, Node 24,
  `@sveltejs/vite-plugin-svelte 7.4.0`, `svelte-check 4.8.2`,
  `@tsconfig/svelte 5.0.9`, `@sveltejs/ts-content-mapper 0.2.2`,
  `@types/node 26.6.12`; Vazirmatn v33.003 + Inter v4.1 bundled with OFL
  licence files.
- Workspace crates stubbed with contracts and tests: `pixia-ir`,
  `pixia-commands`, `pixia-physics`, `pixia-compiler`, `pixia-assets`,
  `pixia-export`, `pixia-agent`, `pixia-runtime-wasm`, `src-tauri` Tauri 2
  shell (typed `schema_version` bridge command, window 1280×800).
- Real home screen (Svelte 5): 3 primary choices (template / continue /
  empty), fa/en toggle with RTL/LTR mirror, real CC0 Kenney sprites in the
  template preview, real SVG icons, exact docs/02 tokens, «ساختهٔ امین»
  creator corner, friendly toast per choice.
- Bundle budget report: JS 24.9 KB gzip (budget 120), CSS 2.7 KB gzip
  (budget 40), dist total 0.86 MB (budget 6 MB).
- Screenshots committed: `screenshots/home-fa-1280x800.png`,
  `home-en-1280x800.png`, `home-fa-1920x1080.png`, `home-en-1920x1080.png`
  (Playwright assertions passed: RTL/LTR, 3 cards, fonts loaded, no
  horizontal overflow, horizontal Persian heading, zero console errors).
- Licence records: `assets-cc0/SOURCE.md` (Kenney CC0) and
  `public/fonts/OFL-*.txt`; CI docs check now enforces font/asset records.

## Documentation package (2026-12-25, Moz)

- 15 main docs (`docs/00`..`docs/14`), 60 stage work orders
  (`docs/stages/stage-00.md`..`stage-59.md`), 9 Pixia agent skills in `.opencode/skills/` + 3 downloaded
  Superpowers skills documented in docs/08 (install on Moz3).
- Downloaded + installed dev tools in `tools/devtools/` (pinned, docs/08):
  @playwright/test 1.66.1 (+ Chromium headless shell), Vitest 5.1.2,
  fast-check 5.0.1, pixelmatch 8.0.0, pngjs 7.0.0, sharp 0.35.6,
  free-tex-packer-core 0.5.0.
- Downloaded CC0 starter art in `assets-cc0/kenney-match3/` (Kenney,
  source/licence in `assets-cc0/SOURCE.md`).
- Locked: Rust heavy cores + TS/Svelte UI only + Rust/WASM runtime sim;
  HTML5 export primary; slice 00-09 then HARD STOP for Amin visual approval.
- Next: building agent starts stage 00 on Moz3 (DeepSeek V4.1 Flash 1214
  free, High, no subagents, tokenrouter-moz3-alpha).

## Stage status

| Stage | Status | Evidence |
|-------|--------|----------|
| 00 Repo, CI and toolchain pins | done | commit 173298e, CI 51852498243 green; home screenshots fa/en 1280+1920; JS 24.9 KB gzip; Rust 1.101.0 + Tauri 2.13.1 pinned (docs/08) |
| 01 IR and Command Bus core (Rust) | not started | — |
| 02 Editor shell: canvas-first UI, fa/en RTL | not started | — |
| 03 Scene editor: place sprites, paint tilemap | not started | — |
| 04 Runtime core: loop, render, input | not started | — |
| 05 Platformer physics and collision (Rust) | not started | — |
| 06 Behaviour cards and sentence builder | not started | — |
| 07 Sample platformer game, complete and beautiful | not started | — |
| 08 HTML5 export, real and verified | not started | — |
| 09 In-tool AI live action (slice) + HARD STOP gate | not started | — |
| 10 Project format hardening: save, autosave, recovery | not started | — |
| 11 Asset import and spritesheet slicing | not started | — |
| 12 Pixel-art editor inside Pixia | not started | — |
| 13 Animation timeline and state machines | not started | — |
| 14 Tilemap depth: autotile, parallax, layers | not started | — |
| 15 Camera system | not started | — |
| 16 Audio engine, SFX synth, music | not started | — |
| 17 HUD and UI builder for games | not started | — |
| 18 Variables, events, sentence builder depth | not started | — |
| 19 Direct code mode (JS/TS scripting) | not started | — |
| 20 Top-down genre: motor, rooms, template | not started | — |
| 21 Endless runner template + procedural chunks | not started | — |
| 22 Puzzle genre template | not started | — |
| 23 2D shooter template | not started | — |
| 24 Platformer depth: moving platforms, slopes, dash | not started | — |
| 25 Enemy AI behaviours | not started | — |
| 26 Particles and juice | not started | — |
| 27 Dialogue, quests, inventory | not started | — |
| 28 Save system, checkpoints, level map | not started | — |
| 29 Template gallery polish + sample games pack | not started | — |
| 30 Agent tools: full catalogue | not started | — |
| 31 Agent playtest-fix loop depth | not started | — |
| 32 Agent safety: confirmations, cost, injection defence | not started | — |
| 33 Agent project understanding and memory | not started | — |
| 34 Agent asset help: library search and generation assist | not started | — |
| 35 Agent builds a whole game from a sentence | not started | — |
| 36 Agent extensions: sandboxed templates and skills | not started | — |
| 37 Agent Persian quality and voice of the assistant | not started | — |
| 38 Agent eval suite and regression gate | not started | — |
| 39 Agent UX polish | not started | — |
| 40 Desktop export: Windows/Linux/macOS | not started | — |
| 41 Android export | not started | — |
| 42 PWA, itch.io package, single-file HTML | not started | — |
| 43 Performance optimizer: atlases, compression, tiers | not started | — |
| 44 Accessibility and input depth | not started | — |
| 45 Game localization system | not started | — |
| 46 Local multiplayer and leaderboards | not started | — |
| 47 Modding and plugin API (data-first) | not started | — |
| 48 Import from Tiled, LDtk, Godot scenes (basic) | not started | — |
| 49 Beta hardening: bug bash and fuzzing | not started | — |
| 50 Interactive onboarding tutorial | not started | — |
| 51 Curated asset library expansion (CC0) | not started | — |
| 52 In-app help and documentation fa/en | not started | — |
| 53 Updater and opt-in crash reports | not started | — |
| 54 Security audit pass | not started | — |
| 55 Weak-PC final performance pass | not started | — |
| 56 Visual polish pass (Amin taste gate) | not started | — |
| 57 Release candidate: packaging and signing | not started | — |
| 58 Store pages, website, launch assets | not started | — |
| 59 v1.0.0 release and postmortem | not started | — |
