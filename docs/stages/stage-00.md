# Stage 00 — Repo, CI and toolchain pins

## Skills to load first

- `.opencode/skills/tauri-rust-core/SKILL.md`

Also re-read: `MASTER-PROMPT.md`, `AGENTS.md`, and the docs named in the
focus below. Downloaded tools/skills registry: `docs/08-tools-versions-licenses.md`
(Playwright/Vitest/fast-check/pixelmatch/sharp/free-tex-packer in
`tools/devtools/`; downloaded Superpowers skills (docs/08); CC0 art in `assets-cc0/`).

## Focus

Tauri 2 + Rust workspace + Svelte 5/TS skeleton that opens to a lively home screen; CI real from day one; versions pinned per docs/08 (re-check latest today, then pin).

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

- App opens: home screen with 3 primary choices, fa/en toggle, creator corner «ساختهٔ امین»
- Cargo workspace with pixia-ir/commands/physics/compiler/assets/export/agent/runtime-wasm crates (stubs with contracts)
- CI: cargo fmt/clippy/test, frontend typecheck+Vitest, bundle budget, docs check — all green
- docs/08 updated with exact pinned versions + licences

## Work (exact)

1. Scaffold Tauri 2 + Svelte 5 + Vite; rust-toolchain.toml pin; workspace Cargo.toml
2. Bundle Vazirmatn + Inter fonts (OFL), design tokens from docs/02 as CSS variables
3. Home screen: template cards (placeholder art from assets-cc0), continue, empty game; RTL mirror works
4. Extend .github/workflows/ci.yml with rust/frontend jobs gated on file existence; keep docs job
5. tools/devtools already downloaded (docs/08): wire npm ci + Playwright into CI cache
6. Update `PROGRESS.md` with evidence; commit + push; confirm CI green.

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

- CI green on push; app screenshot fa+en committed to screenshots/
- Bundle size report printed in CI and within budget
- cargo test + vitest pass (smoke tests)
- Unit tests for new logic; property tests where docs/09 requires them
  (command inverse, serialization, determinism, boundaries).
- Visual stages: real screenshots committed to `screenshots/` and checked
  against the docs/09 visual checklist (canvas share, Persian shaping,
  no vertical-letter bug, alive look).

## Traps and likely bugs

- Electron habits: keep binary/RAM budgets (docs/10) from the first commit
- Hard-coded left/right CSS breaks RTL later — logical properties only
- Pinning 'latest' without recording versions in docs/08
- Claiming done from unit tests alone without running the real artifact.
- Letting TypeScript grow a second data model or a hot algorithm that
  belongs in Rust (docs/01 language split).

## Done criteria

Pushed commit + green CI + `PROGRESS.md` entry with evidence (commit hash,
CI result, test/playtest/screenshot evidence). Then move to the next stage.
