# Pixia

**Pixia** — a 2D game maker that makes the hard specialist work of game
development childishly simple without removing the power underneath.
Drag a hero onto a scene, paint the ground, attach behaviour cards that read
as sentences («وقتی پریدی، صدای پرش پخش کن»), press Play, and share a real
playable game. Persian and English, RTL done right, fast on weak PCs, with
an AI co-builder inside that builds live and playtests its own work.

ساختهٔ امین

## Status

Documentation package complete (15 deep docs, 60 stage work orders, 9 Pixia agent skills + 3 downloaded Superpowers skills (docs/08), downloaded dev tools + CC0 starter art). Product code is built stage
by stage by the building agent (DeepSeek V4.1 Flash, High, no subagents)
under Moz's supervision. First slice = stages 00-09, then a hard visual
gate: screenshots approved by Amin before stage 10.

## Locked shape

- **Rust** for every heavy core (IR, Command Bus, compiler, physics,
  packing, export), **TypeScript + Svelte 5 only for UI**, **Rust->WASM**
  simulation core in exported games. Fastest language per part, hybrid.
- Tauri 2 desktop editor; canvas >=90%; not block-only (scene/tilemap,
  cards, sentences, timeline, forms, code — each area its own method).
- Export: standalone HTML5 (offline folder/zip) first, desktop
  Windows/Linux/macOS from the same runtime, Android later.
- Templates are complete playable games: platformer, top-down, runner,
  puzzle, 2D shooter. Asset library CC0-first with licence records.
- In-tool AI on the user's own API key (OS keyring), acting live on the
  same Command Bus, self-playtesting, confirmations + cost cap + Undo.

## Where things live

- `MASTER-PROMPT.md` — building agent entry point (exact doc map)
- `docs/` — 15 main docs + `docs/stages/stage-00.md` .. `stage-59.md`
- `.opencode/skills/` — 9 Pixia agent skills (+3 downloaded Superpowers skills, docs/08)
- `tools/devtools/` — downloaded pinned dev tools (Playwright, Vitest,
  fast-check, pixelmatch, sharp, free-tex-packer-core); `npm ci` to restore
- `assets-cc0/` — downloaded CC0 starter art (Kenney) with source/licence
- `PROGRESS.md` — evidence ledger; `AGENTS.md` — repository rules

## Licence

Documentation and (future) code: see repository licence decision recorded in
`docs/12-release-packaging.md` before v1.0. Third-party tools/assets keep
their own licences, recorded in `docs/08-tools-versions-licenses.md` and
`assets-cc0/SOURCE.md`. No copyrighted game assets are distributed.

## Security / responsible disclosure
Please report security issues privately via GitHub Security Advisory on `khiyarusa/Pixia` or open an issue without exploit details. See `docs/security-audit.md`.

## Feedback
Issues and ideas in Persian or English are welcome at https://github.com/khiyarusa/Pixia/issues.
