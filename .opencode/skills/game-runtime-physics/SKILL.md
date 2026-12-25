---
name: game-runtime-physics
description: Deterministic fixed-step simulation, platformer/top-down motors, collision. Load for runtime/physics/genre stages.
---

# game-runtime-physics

- 60Hz fixed step, accumulator max 5, render interpolation. No variable dt in simulation.
- One Rust physics crate native + WASM; identical results (tick-hash test). No HashMap iteration in sim; seeded PCG RNG.
- Platformer feel numbers: coyote 100ms, buffer 120ms, fall x1.6, apex hang, max fall 900px/s (docs/05). Tune via sliders, record changes.
- Axis-separated swept AABB; spatial hash cell 128; layers/masks; triggers vs solids distinct.
- No allocation in tick; criterion bench; budgets docs/10.
- Feel regression suite must stay green: jump height, coyote/buffer windows, one-way, slopes, moving platforms.

## Checklist before claiming done

- [ ] Deliverable works in the real running app/export, not only tests
- [ ] fa + en screenshots checked (RTL, no vertical-letter bug) if visual
- [ ] Budgets in docs/10 respected; numbers recorded if perf-relevant
- [ ] Commit pushed, CI green, PROGRESS.md evidence written
