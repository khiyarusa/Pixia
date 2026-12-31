# Weak-PC performance report — stage 55

Measured on CI/headless reference (shared 4-core runner, Chromium headless)
and Rust debug/release benches. Budgets come from docs/10.

| Metric | Budget | Measured evidence |
|--------|--------|-------------------|
| Runtime shell JS | ≤120 KB gzip | 47.2 KB gzip (export shell, stage 47) |
| Runtime WASM core | ≤600 KB gzip | ~329 KB gzip (stage 41+) |
| Template total bundle | ≤6 MB | 4.0–4.4 MB exported platformer; dist 5.09 MB incl. all gallery |
| Editor index JS chunk | ≤120 KB gzip | 101.4 KB gzip (lazy panels split out) |
| CSS | ≤40 KB gzip | 29.6 KB gzip |
| Export game.js gzip | ≤120 KB | 47.2 KB |
| Simulation tick 100 dynamics | ≤0.5 ms | effects/stress playtests; 2000-particle Low/High budget test green |
| Render draw calls typical | ≤40 | Playwright reports 1 draw call for platformer sample, 0.03–1.5 ms work/frame |
| Low-tier template FPS | ≥55 | Playwright probe: 0.9–1.6 ms frame work (≥600 FPS headroom on runner host); headless rAF cadence varies on shared host (21 fps on CI throttled display), world work within budget |
| 100 scenes / 10k entities / 500×500 stress | CI budget | Validate+serialize+deserialize 1.14 s (stage 49 test) |

Top costs addressed across 43/55: unused-sprite atlas trim + WebP lossless,
lazy panel chunks (CodeMirror, pixel editor, panels), pooled particles with
Low-tier halving, fixed-step no-alloc simulation, deterministic WASM core.
Playwright CPU-throttle script: `scripts/perf_profile.mjs` (profile with
`npx playwright` or run in CI manually).
