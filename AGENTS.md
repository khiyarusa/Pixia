# AGENTS.md — Pixia repository rules

You are the building agent. Moz supervises and writes documentation; you
write the product code. Read `MASTER-PROMPT.md` first — it says exactly
where every document lives (`docs/`, stages in `docs/stages/`, skills in
`.opencode/skills/`, downloaded tools in `tools/devtools/`, CC0 art in
`assets-cc0/`).

## Locked decisions

- Name exactly **Pixia**. Fastest language per part: **Rust** heavy cores
  (IR, commands, compiler, physics, packing, export), TypeScript/Svelte 5
  UI only, Rust->WASM runtime simulation. Tauri 2, WebGL2 + Canvas2D fallback.
- One IR + Command Bus; every authoring method and the in-tool AI mutate
  only through typed commands (requires/ensures/inverse). Not block-only.
- UI: canvas >=90%, narrow top/right bars, max 3 primary choices/screen,
  lively animated tidy, real SVG icons (never emoji), real graphics (never
  mockups), creator corner «ساختهٔ امین», human Persian copy, correct RTL,
  no vertical letter-under-letter text, weak-PC budgets (docs/10).
- Export HTML5 standalone primary; desktop same runtime; Android stage 41.
  Templates = complete playable games. CC0-first assets, licence record per
  asset, no copyrighted assets distributed.
- In-tool AI: user's own API key in OS keyring, live Command Bus action
  (cursor/camera/checklist/Undo), self-playtest+fix loop, confirmation for
  delete/broad/export, cost cap, instant stop, full log (docs/07).

## Stage protocol

1. Earliest incomplete stage first (`docs/13-stage-plan.md`, `PROGRESS.md`).
2. Load skills named in the stage file from `.opencode/skills/`.
3. Small steps, brief thinking, never wait for approval inside a stage.
4. Stage done = pushed commit + green CI + PROGRESS.md evidence
   (+ screenshots for visual stages). Never claim done without evidence.
5. Red CI: read failure log, fix first same run, before anything else.
6. Stuck >20 minutes on one bug: skip, note in PROGRESS.md, continue.

## Hard stop after the first slice

Stages 00-09 = vertical slice (editor, sample platformer, HTML5 export,
live AI). After stage 09: screenshots to `screenshots/`, evidence in
PROGRESS.md, and STOP. No stage 10+ until Amin visually approves.

## Never

- No subagents. No secrets/API keys in repo (AI key = OS keyring only).
- No copyrighted assets. No AI-sounding Persian UI copy.
- No heavy dependency without docs/08 entry + docs/10 budget check.
- No direct IR mutation outside the Command Bus; no TS mirror data model;
  no hot algorithm in TypeScript that belongs in Rust.
