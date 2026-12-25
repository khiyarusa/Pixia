# Stage 51 — Curated asset library expansion (CC0)

## Skills to load first

- `.opencode/skills/asset-license-import/SKILL.md`

Also re-read: `MASTER-PROMPT.md`, `AGENTS.md`, and the docs named in the
focus below. Downloaded tools/skills registry: `docs/08-tools-versions-licenses.md`
(Playwright/Vitest/fast-check/pixelmatch/sharp/free-tex-packer in
`tools/devtools/`; downloaded Superpowers skills (docs/08); CC0 art in `assets-cc0/`).

## Focus

Library worth browsing: Kenney packs (platformer/UI/audio), tilesets, characters, music — every asset licence-recorded.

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

- Download + record: Pixel Platformer, UI Pack, Interface Sounds, Music Jingles, RPG Audio, backgrounds
- fa/en tags + search index; style families (pixel/soft) labelled
- Library size budget + on-demand pack download option
- Licence CI check over whole library

## Work (exact)

1. Per-pack licence verification on source page at download time, recorded with date+sha256
2. Thumbnail/waveform generation pipeline
3. Update `PROGRESS.md` with evidence; commit + push; confirm CI green.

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

- Licence check green; search fa keyword finds expected assets
- Installer size within docs/10
- Unit tests for new logic; property tests where docs/09 requires them
  (command inverse, serialization, determinism, boundaries).
- Visual stages: real screenshots committed to `screenshots/` and checked
  against the docs/09 visual checklist (canvas share, Persian shaping,
  no vertical-letter bug, alive look).

## Traps and likely bugs

- Pack licence assumed instead of verified
- Library bloating installer (pack split)
- Claiming done from unit tests alone without running the real artifact.
- Letting TypeScript grow a second data model or a hot algorithm that
  belongs in Rust (docs/01 language split).

## Done criteria

Pushed commit + green CI + `PROGRESS.md` entry with evidence (commit hash,
CI result, test/playtest/screenshot evidence). Then move to the next stage.
