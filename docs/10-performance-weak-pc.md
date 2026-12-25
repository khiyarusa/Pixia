# 10 — Performance budgets (weak PC first)

Reference weak PC: 4-core ~2.5 GHz, 8 GB RAM, integrated graphics, 1366×768.
Reference mid phone: 2021 Android, 4 GB RAM. Budgets are enforced in CI
where measurable and spot-checked per release; exceeding a budget is a bug
with the same priority as a crash.

## Editor budgets

| Metric | Budget |
|--------|--------|
| Cold start to home screen | ≤ 2.5 s |
| Open template project to editable canvas | ≤ 1.5 s |
| Idle RAM (project open) | ≤ 350 MB |
| Canvas pan/zoom/drag | 60 fps, no frame > 25 ms |
| Tile paint stroke (100 tiles) | ≤ 16 ms total, autotile included |
| Command apply (typical edit) | ≤ 2 ms; undo/redo ≤ 2 ms |
| Autosave | ≤ 50 ms, off UI thread |
| Compile for Play (template-sized) | ≤ 800 ms, progress shown |
| Editor binary + assets | ≤ 60 MB installed |

## Exported game budgets

| Metric | Budget |
|--------|--------|
| Runtime shell JS | ≤ 120 KB gzip |
| Runtime WASM core | ≤ 600 KB gzip |
| Template game total download | ≤ 6 MB |
| First interactive (mid phone, local file) | ≤ 2 s |
| Simulation tick (100 dynamics) | ≤ 0.5 ms |
| Simulation tick (500 dynamics + 10k tiles) | ≤ 2 ms PC / 4 ms phone |
| Render draw calls (typical scene) | ≤ 40 |
| Sustained FPS, Low tier, weak PC/phone | ≥ 55 |
| Memory, template game | ≤ 150 MB |

## How the budgets are kept

- Rust for everything hot (docs/01); no allocation in simulation tick;
  pooled particles/entities; spatial hash broadphase; chunked tilemaps.
- Batched WebGL2 rendering, atlas-first art pipeline, dirty-rectangle
  Canvas2D fallback, render-resolution scaling on Low tier.
- Lazy loading: CodeMirror, pixel editor, agent panel load on first open;
  home screen ships none of them. Bundle-size CI gate per chunk.
- Images: max texture 2048², WebP preferred, resize-to-need on export,
  font subsetting. Audio: ogg primary, streamed music, pooled SFX.
- Profiling: criterion benches for Rust hot paths (physics tick, compile,
  atlas pack) tracked in CI; Playwright FPS probe in playtests; a built-in
  «عملکرد» overlay in preview (FPS, tick ms, draw calls) toggled with F9.

## Language-speed rule restated

If a part is CPU-bound, it is Rust. If it is DOM-bound, it is Svelte/TS.
If it runs in the exported game and is simulation, it is Rust/WASM.
Any proposal to move a hot path into TypeScript must bring benchmark numbers
proving the budget still holds — opinion is not evidence.
