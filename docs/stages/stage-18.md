# Stage 18 — Variables, events, sentence builder depth

## Skills to load first

- `.opencode/skills/tilemap-scene-editor/SKILL.md`

Also re-read: `MASTER-PROMPT.md`, `AGENTS.md`, and the docs named in the
focus below. Downloaded tools/skills registry: `docs/08-tools-versions-licenses.md`
(Playwright/Vitest/fast-check/pixelmatch/sharp/free-tex-packer in
`tools/devtools/`; downloaded Superpowers skills (docs/08); CC0 art in `assets-cc0/`).

## Focus

Game logic depth without code: typed variables, lists, timers, random, math sentences, global events, save-persistent flags.

## Locked context (every stage)

- **Pixia** exactly (no suffix). Fastest language per part: **Rust** for heavy
  cores (IR, commands, compiler, physics, packing, export), TypeScript/Svelte
  only for UI, Rust->WebAssembly for exported runtime simulation (docs/01).
- One IR + one Command Bus: mutate only through typed commands with
  requires/ensures/inverse; undo/redo/history/AI all ride the bus.
- Canvas >=90%, narrow top/right bars, max 3 primary choices per screen,
  lively animated tidy UI, real SVG icons (never emoji), real graphics
  (never mockups), discreet creator corner «ساختهٔ امین».
- Persian + English, correct RTL, human Persian copy, vertical
  letter-under-letter text is release-blocking (screenshot-tested).
- Weak-PC numeric budgets (docs/10). No copyrighted assets; licence record
  per library asset (docs/06). No secrets in repo; AI key in OS keyring only.
- No subagents. Building agent: DeepSeek V4.1 Flash 1214 free, High,
  provider tokenrouter-moz3-alpha, server Moz3. Moz supervises/writes docs.

## Deliverables (observable)

- Variable editor: number/bool/text/list, scopes, defaults, persistence flag
- Sentence catalogue depth: math, compare, random range, timer, spawn, tween, wait
- Global event bus cards: broadcast/listen between entities
- Debugger: live variable watch panel during Play

## Work (exact)

1. Type-checked sentence compilation; friendly type errors fa/en
2. Deterministic random/timers in simulation (seeded)
3. Watch panel via change events, zero sim cost when closed
4. Update `PROGRESS.md` with evidence; commit + push; confirm CI green.

## Contracts (requires / ensures)

- requires: previous stage done with evidence in `PROGRESS.md`; skills above
  loaded; tool versions checked in `docs/08-tools-versions-licenses.md`
  (re-check latest release today if this stage first uses a tool, then pin).
- ensures: deliverables above work end-to-end in the real app/export, not
  only in unit tests; IR referential integrity holds; docs/10 budgets
  respected; new commands declare requires/ensures and have inverse/undo.
- invariant: validation before compile/export; exported game playtested
  where export/runtime is touched; Persian copy human; licence records
  complete for any new asset.

## Tests

- Property: random sentence programs compile/typecheck or error cleanly
- Playtest: quest counter + timer + random spawn deterministic across runs
- Unit tests for new logic; property tests where docs/09 requires them
  (command inverse, serialization, determinism, boundaries).
- Visual stages: real screenshots committed to `screenshots/` and checked
  against the docs/09 visual checklist (canvas share, Persian shaping,
  no vertical-letter bug, alive look).

## Traps and likely bugs

- Stringly-typed variables causing runtime surprises
- Random using Math.random (breaks determinism/replay)
- Claiming done from unit tests alone without running the real artifact.
- Letting TypeScript grow a second data model or a hot algorithm that
  belongs in Rust (docs/01 language split).

## Done criteria

Pushed commit + green CI + `PROGRESS.md` entry with evidence (commit hash,
CI result, test/playtest/screenshot evidence). Then move to the next stage.
