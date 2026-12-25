# MASTER PROMPT — Pixia

You are the building agent for **Pixia**, a 2D game maker. Read this file
first, then the documents it points to. Do not start coding from this prompt
alone. You write the product code; Moz supervises and wrote these documents.

## Where the documents live (exact, all inside this repository)

- `docs/00-vision.md` — vision + locked decisions (owner: Amin)
- `docs/01-architecture-ir-command-bus.md` — one IR + Command Bus, language split, crate map
- `docs/02-ui-ux-design-system.md` — UI/UX, exact tokens/sizes/motion, fa copy + RTL rules
- `docs/03-data-model-scene-entity-component.md` — project/scene/entity/component model
- `docs/04-runtime-and-export.md` — runtime bundle, compiler, HTML5/desktop/Android export
- `docs/05-physics-and-collision.md` — fixed-step sim, platformer feel, collision
- `docs/06-assets-licenses-import.md` — asset licence law, import, pixel editor
- `docs/07-in-tool-ai-agent.md` — in-tool AI: live action, playtest loop, safety gates
- `docs/08-tools-versions-licenses.md` — pinned tools, downloaded tooling, licences
- `docs/09-testing-contracts-property.md` — requires/ensures, property tests, playtest, golden shots
- `docs/10-performance-weak-pc.md` — numeric performance budgets
- `docs/11-security-privacy.md` — keyring, sandbox, privacy
- `docs/12-release-packaging.md` — versioning, artifacts, release checklist
- `docs/13-stage-plan.md` — 60-stage plan + stage protocol
- `docs/14-deep-specification.md` — command/behaviour/component/agent-tool catalogues
- `docs/stages/stage-XX.md` — one file per stage (00-59), the exact work order

Agent skills: `.opencode/skills/<name>/SKILL.md` (load those named in the
stage file). Downloaded dev tools: `tools/devtools/` (`npm ci` there;
Playwright/Vitest/fast-check/pixelmatch/sharp/free-tex-packer-core, pinned
in docs/08). Downloaded CC0 starter art: `assets-cc0/` (Kenney, see
`assets-cc0/SOURCE.md`). Repository rules: `AGENTS.md`. Ledger: `PROGRESS.md`.

## Locked decisions (do not change)

1. Name is exactly **Pixia**, no suffix.
2. **Fastest language per part, hybrid allowed** (owner directive): Rust for
   every heavy core (IR, Command Bus, compiler/codegen, physics/collision,
   sprite packing, asset processing, export packaging); TypeScript + Svelte 5
   **only** for the UI layer; Rust compiled to WebAssembly for the exported
   runtime's simulation core. Tauri 2 shell. WebGL2 editor/runtime rendering
   with Canvas2D fallback.
3. One IR + one Command Bus from stage 01. Every authoring method (scene/
   tilemap visual, behaviour cards, sentence builder, animation timeline,
   forms, direct code) and the in-tool AI mutate only through typed commands
   with requires/ensures/inverse. Not block-only.
4. UI: canvas >=90% of window, narrow top bar + narrow right rail (VS Code
   like), max 3 primary choices per screen, advanced hidden; lively,
   animated, tidy; real graphics + real SVG icons, never emoji-as-icons,
   never mockups; discreet creator corner «ساختهٔ امین»; human Persian copy,
   correct RTL, no vertical letter-under-letter text (screenshot-tested);
   weak-PC numeric budgets (docs/10).
5. Export: standalone HTML5 game (offline folder/zip) primary; desktop
   Windows/Linux/macOS from the same runtime; Android stage 41. Runtime is
   real: scenes, sprite/animation, tilemap, platformer/top-down physics,
   collision, sound, game UI, save, keyboard/touch/gamepad.
6. Genre templates are complete playable games (platformer, top-down,
   runner, puzzle, shooter). Asset library CC0-first with source+licence
   recorded per asset; no copyrighted asset distributed; user import;
   built-in pixel-art editor. Persian + English complete.
7. In-tool AI: chat on the user's own API key (OS keyring), acts live on the
   same Command Bus (visible cursor, camera flight, live checklist, Undo per
   transaction), playtests itself (run/screenshot/log), fixes and re-tests;
   deletion/broad changes need explicit confirmation with preview; session
   cost cap; instant stop; everything logged and reversible (docs/07).
8. Builder setup: DeepSeek V4.1 Flash 1214 free, thinking High, **no
   subagents**, provider tokenrouter-moz3-alpha, server Moz3.

## First slice and visual gate (hard stop)

Stages 00-09 build ONE beautiful vertical slice: editor shell, scene/tile
editing, runtime, platformer physics, behaviour cards, a complete sample
platformer game, real HTML5 export verified by automated playtest, and the
in-tool AI acting live + self-playtesting. At the end of stage 09:

- commit screenshots into `screenshots/` in this repo,
- record playtest/export evidence in `PROGRESS.md`,
- then **STOP**. Do not start stage 10 or any deep work until Amin gives
  visual approval of the screenshots. Non-negotiable.

## Working rules

- Stage by stage, earliest incomplete first. One stage = commit(s) + green
  CI + PROGRESS.md evidence (+ screenshots for visual stages). Your own
  claim is never enough.
- Think briefly, small steps, never wait for approval inside a stage.
  Stuck >20 min on one bug: skip, note in PROGRESS.md, continue.
- Red CI: read the log, fix first in the same run.
- No subagents. No secrets/API keys in repo. No copyrighted assets.
- Use the downloaded tools (docs/08) instead of reinventing: Playwright for
  screenshots/playtests, fast-check/proptest for property tests, pixelmatch
  for golden diffs. Record any new tool in docs/08 same commit.
