# 01 — Architecture: one IR, one Command Bus, Rust core

## The spine

Pixia has exactly one source of truth for a project: the **IR** (intermediate
representation), a typed, versioned data model owned by Rust. Every way of
editing — dragging a sprite, painting tiles, behaviour cards, the sentence
builder, forms, direct code, the in-tool AI — is a *view* over the IR that
mutates it only by sending **commands** through the **Command Bus**. No view
ever edits IR structures directly. No feature gets a side channel.

```
  Scene editor ─┐
  Tile painter ─┤
  Behaviour cards┤        ┌─────────────┐      ┌──────────────────┐
  Sentence bldr ─┼──────► │ Command Bus │ ───► │ IR (Rust, typed) │
  Forms / code ─┤  typed  │ validate    │      │ scenes, entities │
  In-tool AI ───┘ commands│ apply, log  │      │ components, assets│
                          │ inverse     │      └────────┬─────────┘
                          └─────────────┘               │
                        undo/redo · history · replay    ▼
                                              compiler (Rust) ─► runtime
                                              packager (Rust)    bundle
```

Why this is non-negotiable:

- **Undo/redo** is free and total: every command carries its inverse.
- **The AI agent** acts exactly like the user, visibly, and every AI
  transaction is one Undo step. There is no privileged AI backdoor to audit.
- **Testing** becomes property-based: random command sequences must keep IR
  invariants and undo must restore the exact prior state (docs/09).
- **Replay/playtest**: a recorded command + input stream reproduces a session
  deterministically, which is how automated playtests verify fixes.
- **Future collaboration** needs no rewrite: commands are the sync unit.

## Language split (locked, with reasons)

Owner directive: fastest suitable language per part; hybrid is fine.

| Part | Language | Why this is the fastest correct choice |
|------|----------|----------------------------------------|
| IR, Command Bus, validation | Rust | Hot path for every edit; type safety makes invalid IR unrepresentable; zero GC pauses while dragging |
| Compiler / codegen (IR → runtime bundle) | Rust | Whole-project transforms; must feel instant on weak PCs |
| Physics + collision (editor preview and exported game) | Rust, one crate, native in editor + **WebAssembly in export** | Identical deterministic simulation everywhere; WASM is near-native speed in browser; one implementation, no JS/Rust drift |
| Sprite atlas packing, image processing, audio transcoding | Rust (`image` crate family) | CPU-heavy batch work; parallel with rayon where safe |
| Export packaging (zip, desktop bundle, Android) | Rust | File-heavy, must be fast and atomic |
| Editor UI (panels, menus, forms, cards) | TypeScript + Svelte 5 | UI bottleneck is iteration speed and DOM, not CPU; Svelte compiles away, tiny runtime, fits weak-PC budget |
| Editor canvas rendering | TypeScript + WebGL2 (Canvas2D fallback) | GPU-bound; language irrelevant, draw-call discipline matters (docs/10) |
| Exported runtime shell (boot, input, audio graph, renderer) | TypeScript, thin | Glue only; all simulation in Rust/WASM. Shell budget ≤ 120 KB gzip |
| User scripting inside games | JavaScript/TypeScript subset, sandboxed | Users and the AI already know it; runs in a worker/isolated context, never with editor privileges (docs/11) |
| Build/test tooling | Node (Vite, Vitest, Playwright), cargo | Ecosystem standard; pinned in docs/08 |

Rules that keep the split honest:

- TypeScript never reimplements a Rust-core algorithm "for convenience".
  If the UI needs a computed value (collision preview, atlas layout, cost
  estimate), it asks Rust through the Tauri command bridge or the WASM module.
- The Rust core has **no UI dependency** and compiles for: native (editor),
  `wasm32-unknown-unknown` (export runtime + editor preview), and test targets.
- Every Rust↔TS boundary is a typed, versioned message schema. No `any`, no
  ad-hoc JSON shapes invented at call sites. Schema changes bump a version
  constant and update both sides in the same commit.

## Crate map (workspace)

| Crate | Responsibility | May depend on |
|-------|----------------|---------------|
| `pixia-ir` | IR types, IDs, versioning, serialization, invariants, migrations | — |
| `pixia-commands` | Command definitions, validation, apply/inverse, transactions, history | ir |
| `pixia-physics` | Fixed-step simulation, AABB/platformer/top-down movement, collision layers, spatial hash | ir (types only) |
| `pixia-compiler` | IR → runtime bundle (scene bake, behaviour compile, dead-code strip) | ir, physics |
| `pixia-assets` | Import, slicing, atlas packing, image/audio processing, licence records | ir |
| `pixia-export` | HTML5/desktop/Android packaging, atomic writes, size reports | ir, compiler, assets |
| `pixia-agent` | In-tool AI tool surface over the Command Bus, safety gates, playtest harness | commands, compiler, export |
| `pixia-runtime-wasm` | wasm-bindgen surface exposing physics+simulation to the runtime shell | physics, ir |
| `src-tauri` | Tauri shell, OS keyring, file dialogs, window, updater | all core crates |

Frontend (`src/`): Svelte 5 components, canvas renderer, i18n (fa/en),
design tokens from docs/02. Frontend state is a *projection* of IR slices it
subscribed to; it never owns project truth.

## IR essentials (full model in docs/03)

- Every node has a stable `Id` (u64, never reused within a project, allocated
  by Rust). Names are display data, never identity.
- IR is a tree of scenes → layers → entities → components, plus project-level
  tables (assets, variables, behaviours, animations, sounds, UI screens).
- All references are by `Id` and are checked by validation; a dangling
  reference is a validation error, never a runtime surprise.
- IR serializes to a versioned JSON project file (`project.pixia.json`) plus
  an `assets/` folder. Human-diffable, git-friendly, no binary lock-in.
- Schema migrations are Rust functions `migrate_vN_to_vN1`, tested with golden
  project files from every released version. Opening an old project never
  loses data silently; migration notes are shown to the user.

## Command Bus essentials (catalogue in docs/14)

- A command is a typed enum variant with: payload, `requires` (preconditions),
  `ensures` (postconditions), `inverse()` for undo, and a human-readable
  label in fa/en for history UI ("جابه‌جا کردن قهرمان" / "Move Hero").
- Commands apply inside **transactions**: a user gesture (drag = many small
  moves) or an AI plan (many commands) is one transaction = one Undo step.
- Validation runs before apply. A failing command changes nothing and returns
  a typed error the UI turns into a friendly message — never a panic, never a
  half-applied state.
- The bus emits change events (which Ids changed, how) so views re-render
  only what changed. Full-project re-render on every edit is forbidden.
- History is bounded (default 200 transactions) and persisted with the project
  so Undo survives restart for the last session.
- Every command execution is logged (actor: user/AI/system, label, timestamp)
  — this log is the AI audit trail and the support/debug goldmine.

## Determinism contract

Simulation (physics, behaviours, timers, RNG) is deterministic: fixed timestep
(60 Hz, docs/05), seeded RNG stored in IR, no wall-clock or HashMap-iteration
nondeterminism in simulation paths, float operations in a fixed order.
Same project + same input stream ⇒ same result, in editor preview, in HTML5
export, on desktop, in CI playtests. This is what makes automated playtesting
and AI self-verification trustworthy. Any nondeterminism found is a bug with
a regression test, not a shrug.

## Editor ↔ runtime relationship

The editor preview **is** the runtime: pressing Play compiles the current IR
through `pixia-compiler` and runs the same runtime bundle that export ships,
inside the editor canvas. There is no separate "editor simulation" that can
drift from the exported game. If it plays in the editor, it plays exported;
the automated playtest (docs/09) proves it on every relevant stage.

## Threading and responsiveness

- UI thread never blocks on Rust work > 8 ms. Heavy jobs (compile, pack,
  export, asset processing) run on Rust worker threads with progress events
  and cancellation; the UI shows a lively progress state, never a frozen app.
- Canvas rendering is decoupled from simulation: render at display rate,
  simulate at fixed 60 Hz with interpolation (docs/05).
- Autosave is incremental (changed slices only) and atomic (write-temp-rename).

## What is forbidden

- Direct IR mutation outside the Command Bus (including "just for preview").
- A second data model in TypeScript that mirrors IR and can drift.
- Network calls from the editor except: user-configured AI API, opt-in update
  check, opt-in crash report. No analytics, no phone-home.
- Heavy dependencies without a docs/08 entry (version, licence, size, reason)
  and a docs/10 budget check.
