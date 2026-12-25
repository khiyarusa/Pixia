# 13 — The 60-stage plan and stage protocol

## Stage protocol (locked)

1. Earliest incomplete stage first. Load the skills named in the stage file
   from `.opencode/skills/` before starting it.
2. Small steps, brief thinking, never wait for approval inside a stage.
3. A stage is done only with: pushed commit + green CI + `PROGRESS.md`
   entry with evidence (commit, CI run, test/playtest/screenshot evidence).
   The agent's own claim is never evidence.
4. Red CI: read the failure log, fix first in the same run, before features.
5. Stuck > 20 minutes on one bug: skip it, note it in `PROGRESS.md`, continue.
6. No subagents. One builder. Moz supervises; the builder writes product code.
7. Every stage respects: IR + Command Bus only mutation, Rust for heavy
   cores, canvas >= 90%, fa/en + RTL, weak-PC budgets, licence records.

## First slice and the hard stop (stages 00-09)

Stages 00-09 build ONE beautiful vertical slice: editor shell, scene/tile
editing, runtime, platformer physics, behaviour cards, a complete sample
platformer game, real HTML5 export verified by automated playtest, and the
in-tool AI acting live and playtesting itself. After stage 09: commit
screenshots to `screenshots/`, record evidence in `PROGRESS.md`, then
**STOP**. Stage 10+ is forbidden until Amin visually approves the
screenshots. This stop is explicit and non-negotiable.

## The 60 stages

| Stage | Title | Skills |
|-------|-------|--------|
| 00 | Repo, CI and toolchain pins | tauri-rust-core |
| 01 | IR and Command Bus core (Rust) | tauri-rust-core |
| 02 | Editor shell: canvas-first UI, fa/en RTL | persian-rtl-ui, canvas-webgl-weak-pc |
| 03 | Scene editor: place sprites, paint tilemap | tilemap-scene-editor |
| 04 | Runtime core: loop, render, input | game-runtime-physics, canvas-webgl-weak-pc |
| 05 | Platformer physics and collision (Rust) | game-runtime-physics |
| 06 | Behaviour cards and sentence builder | tilemap-scene-editor, persian-rtl-ui |
| 07 | Sample platformer game, complete and beautiful | visual-qa-gate, game-runtime-physics |
| 08 | HTML5 export, real and verified | export-html5-desktop |
| 09 | In-tool AI live action (slice) + HARD STOP gate | ai-tool-safety, visual-qa-gate |
| 10 | Project format hardening: save, autosave, recovery | tauri-rust-core |
| 11 | Asset import and spritesheet slicing | asset-license-import |
| 12 | Pixel-art editor inside Pixia | canvas-webgl-weak-pc, asset-license-import |
| 13 | Animation timeline and state machines | tilemap-scene-editor |
| 14 | Tilemap depth: autotile, parallax, layers | tilemap-scene-editor |
| 15 | Camera system | game-runtime-physics |
| 16 | Audio engine, SFX synth, music | asset-license-import |
| 17 | HUD and UI builder for games | persian-rtl-ui |
| 18 | Variables, events, sentence builder depth | tilemap-scene-editor |
| 19 | Direct code mode (JS/TS scripting) | tauri-rust-core, ai-tool-safety |
| 20 | Top-down genre: motor, rooms, template | game-runtime-physics |
| 21 | Endless runner template + procedural chunks | game-runtime-physics |
| 22 | Puzzle genre template | tilemap-scene-editor |
| 23 | 2D shooter template | game-runtime-physics |
| 24 | Platformer depth: moving platforms, slopes, dash | game-runtime-physics |
| 25 | Enemy AI behaviours | ai-tool-safety |
| 26 | Particles and juice | canvas-webgl-weak-pc |
| 27 | Dialogue, quests, inventory | persian-rtl-ui |
| 28 | Save system, checkpoints, level map | tauri-rust-core |
| 29 | Template gallery polish + sample games pack | visual-qa-gate |
| 30 | Agent tools: full catalogue | ai-tool-safety |
| 31 | Agent playtest-fix loop depth | ai-tool-safety, visual-qa-gate |
| 32 | Agent safety: confirmations, cost, injection defence | ai-tool-safety |
| 33 | Agent project understanding and memory | ai-tool-safety |
| 34 | Agent asset help: library search and generation assist | asset-license-import, ai-tool-safety |
| 35 | Agent builds a whole game from a sentence | ai-tool-safety, visual-qa-gate |
| 36 | Agent extensions: sandboxed templates and skills | ai-tool-safety |
| 37 | Agent Persian quality and voice of the assistant | persian-rtl-ui, ai-tool-safety |
| 38 | Agent eval suite and regression gate | ai-tool-safety |
| 39 | Agent UX polish | visual-qa-gate, ai-tool-safety |
| 40 | Desktop export: Windows/Linux/macOS | export-html5-desktop |
| 41 | Android export | export-html5-desktop |
| 42 | PWA, itch.io package, single-file HTML | export-html5-desktop |
| 43 | Performance optimizer: atlases, compression, tiers | canvas-webgl-weak-pc |
| 44 | Accessibility and input depth | persian-rtl-ui |
| 45 | Game localization system | persian-rtl-ui |
| 46 | Local multiplayer and leaderboards | game-runtime-physics |
| 47 | Modding and plugin API (data-first) | ai-tool-safety |
| 48 | Import from Tiled, LDtk, Godot scenes (basic) | asset-license-import |
| 49 | Beta hardening: bug bash and fuzzing | tauri-rust-core, visual-qa-gate |
| 50 | Interactive onboarding tutorial | visual-qa-gate, persian-rtl-ui |
| 51 | Curated asset library expansion (CC0) | asset-license-import |
| 52 | In-app help and documentation fa/en | persian-rtl-ui |
| 53 | Updater and opt-in crash reports | tauri-rust-core |
| 54 | Security audit pass | ai-tool-safety |
| 55 | Weak-PC final performance pass | canvas-webgl-weak-pc |
| 56 | Visual polish pass (Amin taste gate) | visual-qa-gate, persian-rtl-ui |
| 57 | Release candidate: packaging and signing | export-html5-desktop |
| 58 | Store pages, website, launch assets | visual-qa-gate |
| 59 | v1.0.0 release and postmortem | visual-qa-gate |

## Phase map

| Phase | Stages | Outcome |
|-------|--------|---------|
| Slice | 00-09 | Playable sample platformer + HTML5 export + live AI, then hard stop |
| Core depth | 10-19 | Save, import, pixel editor, animation, tilemap, camera, audio, HUD, logic, code |
| Genres | 20-29 | Top-down, runner, puzzle, shooter, platformer depth, enemies, juice, story, save, gallery |
| Agent depth | 30-39 | Full tools, playtest-fix loop, safety, memory, whole-game builds, evals |
| Platforms | 40-49 | Desktop, Android, PWA/itch, optimizer, accessibility, localization, 2P, mods, import, hardening |
| Release | 50-59 | Onboarding, library, help, updater, security, performance, polish, RC, launch, v1.0 |
