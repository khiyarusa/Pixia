---
name: canvas-webgl-weak-pc
description: Editor/runtime canvas rendering on weak PCs: WebGL2 batching, Canvas2D fallback, budgets. Load for rendering/perf stages.
---

# canvas-webgl-weak-pc

- Canvas >=90% of window; narrow top bar + rail; inspector is overlay (docs/02).
- Batch by atlas/layer; target <=40 draw calls typical scene; count them in F9 overlay.
- No per-frame allocation in render loop; pool buffers; dirty-region redraw in editor.
- Pixel art: nearest-neighbour, integer zoom pixel-perfect, no shimmer (camera rounding option).
- Quality tiers scale visuals only, never simulation. Low tier >=55fps on reference weak PC.
- Canvas2D fallback must be correct, not pretty-identical; test both paths in Playwright.
- Bundle budgets: shell JS <=120KB gzip, WASM <=600KB gzip (docs/10), CI-gated.

## Checklist before claiming done

- [ ] Deliverable works in the real running app/export, not only tests
- [ ] fa + en screenshots checked (RTL, no vertical-letter bug) if visual
- [ ] Budgets in docs/10 respected; numbers recorded if perf-relevant
- [ ] Commit pushed, CI green, PROGRESS.md evidence written
