# 00 — Vision and locked decisions

## What Pixia is

**Pixia** is a 2D game maker for people who have never written code, with the
power ceiling of a real engine. A child can open it, pick a template, drag a
hero onto a scene, paint ground tiles, attach behaviour cards ("when I press
jump, jump higher"), press Play, and share a real playable game the same
evening. A serious maker can open the same project, switch any part to forms,
timelines, sentence builders or direct code, tune physics numbers, and export
a fast standalone game for web and desktop. Nothing in Pixia is a toy demo:
every template is a complete playable game, every export actually runs, and
the editor never shows a mockup in place of a working feature.

The name is exactly **Pixia** — no suffix, no "Studio", no "Engine" after it,
in the app, the repo, the window title and exported games' credits line.

## The one-sentence test

Every feature must pass this test before it is designed further:

> A hard, specialist thing (game physics, animation state machines, tilemaps,
> export packaging) becomes childishly simple in one obvious move, without
> removing the power underneath.

If a screen needs a manual to understand, the screen is wrong, not the user.
If a simplification removes a capability a real game needs, the simplification
is wrong, not the capability. Both failures are bugs.

## Locked decisions (owner: Amin, 2026-12-25 — do not relitigate)

| # | Decision | Why |
|---|----------|-----|
| 1 | Name is exactly **Pixia** | Owner directive; exact names matter |
| 2 | Fastest suitable language per part, hybrid allowed: **Rust** for every heavy core (IR, command bus, compiler/codegen, physics/collision, sprite packing, asset processing, export packaging), **TypeScript + Svelte 5 only for the UI layer**, **Rust compiled to WebAssembly** for the exported runtime's simulation core | Owner directive: "fastest language like Rust, hybrid is fine". Speed is a feature on weak PCs; UI iteration speed matters more than UI raw speed |
| 3 | Shell: **Tauri 2** desktop app (Windows/Linux/macOS) | Small binary, low RAM vs Electron, Rust-native, fits decision 2 |
| 4 | One **IR + one Command Bus** from stage 01. Every authoring method and the in-tool AI mutate the project only through typed commands | Undo, history, AI live-action, replay, testing and collaboration-readiness all come from this one spine |
| 5 | Not block-only. Each area uses its own best method: visual scene/tilemap editor, behaviour cards, sentence builder, animation timeline, forms, direct code | Owner taste, proven in BotForge/Pythonia/Syntaxia; blocks everywhere would be shallow |
| 6 | Canvas ≥ 90% of the window, narrow top bar + narrow right bar (VS Code-like), max **3 primary choices per screen**, advanced options hidden behind one clear "more" affordance | Owner UI taste; a beginner's brain must not hang |
| 7 | Lively, animated, tidy UI; real graphics, real SVG icons, **never emoji as icons**, never raw shapes pretending to be a product | Mockup-looking labs were rejected by the owner before |
| 8 | Persian + English fully, correct RTL, human Persian copy (never AI-sounding), vertical letter-under-letter text bug is a release-blocking defect, screenshot-tested | Owner is Persian-speaking; his users are too |
| 9 | Discreet creator corner in the app: «ساختهٔ امین» | Owner signature in all his apps |
| 10 | Primary export: **standalone HTML5 game** (one folder/zip, runs offline, no server). Desktop export Windows/Linux/macOS from the same runtime. Android in later stages (stage 41) | Web export is the fastest path to "my friend can play my game"; one runtime keeps behaviour identical everywhere |
| 11 | Genre templates are complete playable games: platformer, top-down adventure, endless runner, puzzle, 2D shooter | A template that is not fun to play teaches nothing |
| 12 | Asset library only from free-licensed sources (CC0 first), source + licence recorded per asset; **no copyrighted asset is ever distributed**; user import of own images/sounds; built-in pixel-art editor | Legal safety and owner directive |
| 13 | In-tool AI agent: chat with the **user's own API key** (OS keyring), acts live on the same Command Bus with visible cursor, camera flight, live checklist, per-transaction Undo; it playtests the game itself (run, screenshot, log), fixes and re-tests; deletion/broad changes need explicit confirmation with preview; per-session cost cap; instant stop; everything logged and reversible | Owner directive; same pattern as SanForge/Andia |
| 14 | Weak-PC performance budgets are numeric and enforced in CI (docs/10) | Owner's users include weak systems; "optimized" without numbers is a lie |
| 15 | Building agent: DeepSeek V4.1 Flash 1214 free, thinking High, **no subagents**, provider tokenrouter-moz3-alpha, on server Moz3. Moz supervises and writes docs/prompts; the building agent writes product code | Owner setup |
| 16 | First slice = stages 00–09, then a **hard stop**: screenshots committed, Amin visually approves, only then stage 10 | Owner process; graphics-heavy work is gated on his eyes |

## Who it is for, in order

1. **The curious beginner** (often Persian-speaking, often young): wants a game
   today, zero code, zero English manuals. Default path is built for them.
2. **The hobbyist who outgrew templates**: wants numbers, custom behaviours,
   their own art and sounds, and a game that does not feel like a template.
3. **The power user / the in-tool AI**: direct code, full IR access, export
   control. Same project file, no conversion, no "pro mode" fork.

Pixia is explicitly **not** trying to be Unity/Godot. It wins by being the
fastest path from idea to a real, shareable 2D game, in Persian and English,
on a weak PC, with an AI co-builder inside.

## What "done" means in Pixia

A feature is done only when all of these are true in the real artifact:

- It works in the running editor, not only in unit tests.
- A game using it exports to HTML5 and plays correctly in a clean browser.
- Screenshots of it look alive and tidy (docs/09 visual checklist).
- Persian and English both render correctly, RTL included.
- It respects the performance budgets in docs/10 on the reference weak PC.
- The stage's contracts (requires/ensures) and tests in docs/09 pass in CI.

The building agent's own claim is never evidence. Commit + green CI +
PROGRESS.md evidence + screenshots (visual stages) is evidence.

## Non-goals (locked out, do not build)

- 3D anything. Pixia is 2D; depth comes from layers/parallax, not meshes.
- A built-in AI that requires Pixia's own servers or keys. The agent uses the
  user's own API key only; the editor is fully usable with no AI at all.
- Online multiplayer in v1 (local 2-player yes, stage 46; netcode no).
- A store/marketplace inside the app in v1. Sharing = exported files.
- Telemetry by default. Crash reports are opt-in only (stage 53).
- Distributing any asset whose licence is not recorded and permissive.

## Product shape at v1.0 (stage 59)

- Editor: scene editor, tilemap painter with autotile, sprite/animation
  editor with timeline + state machine, pixel-art editor, behaviour cards,
  sentence builder, forms, direct code (JS/TS scripting), HUD/UI builder,
  dialogue/quest/inventory systems, particle/juice tools, camera tools.
- Runtime: deterministic fixed-step simulation (Rust/WASM core), WebGL2
  renderer with Canvas2D fallback, platformer + top-down physics, collision
  layers, audio (music/SFX, WebAudio), save system, keyboard/touch/gamepad.
- Templates: 5 complete games (platformer, top-down, runner, puzzle, shooter).
- Asset library: curated CC0 sprites/tiles/sounds/music with licence records.
- In-tool AI: full build/playtest/fix loop under the safety rules of docs/07.
- Exports: HTML5 folder/zip (offline), Windows/Linux/macOS desktop, Android.
- Languages: Persian (RTL) and English, switchable live, in editor and games.

## How to read the rest of the docs

- docs/01 architecture (IR + Command Bus, language split, crate map)
- docs/02 UI/UX + design system (exact sizes, colours, motion, copy rules)
- docs/03 scene/entity/component data model
- docs/04 runtime + export pipeline
- docs/05 physics + collision
- docs/06 assets, licences, import, pixel-art editor
- docs/07 in-tool AI agent
- docs/08 tools, pinned versions, licences, downloaded tooling
- docs/09 testing: contracts, property tests, automated playtest, golden shots
- docs/10 performance budgets for weak PCs
- docs/11 security + privacy
- docs/12 release + packaging
- docs/13 the 60-stage plan + stage protocol
- docs/14 deep specification: node/command/behaviour catalogue
- docs/stages/stage-XX.md — the exact work order for each stage
