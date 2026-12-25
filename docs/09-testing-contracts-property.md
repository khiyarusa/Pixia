# 09 — Testing: contracts, property tests, playtest, golden screenshots

## The evidence rule

A stage is done only with: pushed commit + green CI + PROGRESS.md entry with
evidence + screenshots for visual stages. Tests below are how evidence is
produced. "It works on my machine" and the agent's own claim are not evidence.

## Contracts (Rattle-style requires/ensures)

Every command, compiler pass and public Rust API declares:

- `requires` — preconditions; violation = typed error, no state change.
- `ensures` — postconditions; checked in debug/test builds after execution.
- `invariant` — properties that always hold (IR referential integrity,
  determinism, licence-record completeness).

Contracts live in code (debug assertions + doc comments) and are mirrored in
stage files. A command without an inverse and contract does not merge.

## Property-based tests (proptest in Rust, fast-check in TS)

| Property | Generator | Must hold |
|----------|-----------|-----------|
| Command inverse | Random valid command sequences on random IR | Apply then undo-all ⇒ byte-identical IR |
| Serialization round-trip | Random IR | serialize → parse ⇒ equal IR; serialize twice ⇒ identical bytes |
| Validation totality | Random mutated IR (dangling refs, bad indices) | Validation errors, never panics |
| Migration | Golden projects of every schema version | Migrate ⇒ valid current IR, content preserved |
| Physics determinism | Random input streams, fixed seed | Same hash of positions after N ticks, native = WASM |
| Collision no-tunnel | Random fast bodies vs thin walls | No pass-through at ≤ 4000 px/s |
| Compiler determinism | Random projects | Two compiles ⇒ identical bundle hash |
| Atlas packing | Random sprite sets | No overlaps, all sprites placed, padding respected |
| Tile autotile | Random tile neighbourhoods | Chosen tile matches rule table for all 256 masks |

## Automated playtest (the Pixia signature test)

Every template and the slice sample game ship a playtest script: deterministic
input stream (walk, jump, collect, die, respawn, reach goal) executed against
the real runtime bundle — in-editor headlessly and, for export stages, in
real Chromium via Playwright (docs/08) against the exported HTML5 folder.
Assertions: goal reached, coins == expected, deaths == expected, zero console
errors, FPS ≥ 55 average on CI hardware, screenshot at defined moments.
A playtest failure blocks the stage. This same harness powers the in-tool
AI's self-verification (docs/07).

## Golden screenshots + visual checklist

Playwright captures: home (fa/en), editor empty, editor with sample scene
(fa/en), inspector, behaviour cards, Play mode, export dialog, agent panel.
Diffed with pixelmatch (threshold documented per shot; animation frozen via
test flag for determinism). Human checklist on every visual stage:

- [ ] Canvas ≥ 90% of window in scene editor
- [ ] Persian text shaped correctly, RTL layout mirrored, **no vertical
      letter-under-letter text anywhere**
- [ ] Real SVG icons, no emoji icons, no raw-shape mockups
- [ ] Max 3 primary choices visible per screen
- [ ] Creator corner «ساختهٔ امین» present and discreet
- [ ] Looks alive: real sprites, shadows/glow where designed, tidy spacing
- [ ] 1280×800 and 1920×1080 both clean; UI zoom 110% clean

Golden updates require eyeballing the diff and noting why in PROGRESS.md.
Blindly accepting new goldens is forbidden.

## CI pipeline (.github/workflows/ci.yml)

Docs stage (now): structure/link/count checks via `scripts/check_docs.py`.
From stage 00, additionally: `cargo fmt/clippy/test`, frontend typecheck +
Vitest, bundle-size budgets (docs/10), Playwright screenshot + playtest
suite, licence-record check over `assets-cc0/` and templates. Red CI:
read the log, fix first in the same run, never stack features on red.

## Bug protocol

Reproduce → failing test → fix → test green → note in PROGRESS.md if it was
a class of bug (add property/regression coverage). Stuck > 20 minutes on one
bug: skip, note, continue; return with fresh eyes. Load the downloaded
`systematic-debugging` skill (docs/08) before guessing at causes.
