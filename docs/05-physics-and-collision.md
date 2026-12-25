# 05 — Physics and collision

## Philosophy

Pixia physics is **game-feel physics**, not a rigid-body simulator. Games
need a hero who jumps exactly as high as the designer tuned, lands crisply,
and never tunnels through a floor — deterministically, at 60 Hz, on a weak
phone. That means custom AABB-based movement in Rust (native + WASM, one
crate `pixia-physics`), not a general physics engine. Rapier2D was evaluated
and rejected for the core: excellent engine, wrong tool — solver nondeterminism
risk across platforms, size cost in WASM, and platformer feel still needs a
custom character controller on top. (Recorded in docs/08 so nobody re-litigates
without new evidence.)

## Fixed-step simulation

- Tick: 60 Hz fixed (`dt = 1/60`), accumulator with max 5 steps/frame,
  render interpolation between last two states. Slow device ⇒ game slows
  gracefully, never spirals, never changes jump heights.
- All simulation math in `f32` with fixed operation order; no HashMap
  iteration in sim paths (sorted/`Vec` structures only); seeded RNG (PCG)
  state stored in save + replay. Same inputs ⇒ same outputs, everywhere.
- Coordinate system: pixels, y down. Gravity default +1800 px/s² (tunable
  0–4000 per scene), jump velocity derived from desired jump height so
  designers tune «ارتفاع پرش: ۳ بلوک» not raw velocity.

## Platformer motor (the heart — tune until it feels great)

- Run: acceleration 4000 px/s² ground / 2600 air, friction stop in ~80 ms,
  max speed default 260 px/s. Turning is snappy, not slippery, by default.
- Jump: variable height (release early = shorter), **coyote time 100 ms**,
  **jump buffer 120 ms**, fall gravity multiplier 1.6×, apex hang (gravity
  0.5× near apex while rising slowly), max fall 900 px/s. These five numbers
  are the difference between "floaty toy" and "real game" — all exposed as
  friendly sliders with fa/en labels, all in IR, all covered by feel tests.
- Wall slide + wall jump (toggle per prefab), double jump (count tunable),
  dash (stage 24), crouch, ladder climb, swimming zone modifier.
- One-way platforms (jump up through, land on top, down+jump to drop),
  moving platforms (carry rider, including vertical crush handling: push out,
  never jitter), slopes (≤ 45° walkable, slide on steeper), ice (low friction),
  conveyor (surface velocity), springs, hazards with knockback + i-frames.

## Top-down motor

8-direction movement with acceleration/friction, diagonal speed normalised,
aim direction separate from move direction for shooters, pushable blocks,
trigger zones, room-based camera option. Same collision core as platformer.

## Collision model

- Shapes: AABB (default), circle, capsule (for characters). Rotation does not
  affect collision shapes in v1 (documented honestly in UI; visual rotation
  is free). Tile collision from tile properties (docs/03).
- Layers + masks: named layers (زمین، قهرمان، دشمن، گلوله، جمع‌کردنی…),
  matrix editor with checkboxes; default matrix sane per template. Triggers
  (overlap events) distinct from solids (blocking).
- Broadphase: spatial hash (cell 128 px), rebuilt per tick for dynamics,
  static tile chunks cached. Narrowphase: swept AABB for fast movers
  (bullets) so nothing tunnels at 60 Hz up to 4000 px/s.
- Resolution order is deterministic: axis-separated movement (X then Y for
  platformer), sorted by entity Id. Corner cases (inside corner, ceiling
  bonk, platform edge) have named regression tests — see stage 05/24.
- Events: `onCollide`, `onTriggerEnter/Exit`, `onGround`, `onCeiling`,
  `onWall` delivered to behaviours in deterministic order.

## Feel test suite (docs/09)

Golden playtests assert: jump height in px ±1, time-to-apex, coyote jump
succeeds at 90 ms and fails at 130 ms, buffered jump fires on landing,
one-way platform pass/drop, moving platform carry without jitter (position
variance bound), slope climb at 45°, bullet at 3000 px/s hits 8 px wall.
If a physics change breaks feel numbers, CI goes red before users feel it.

## Performance budget (docs/10)

500 dynamic bodies + 10k tile colliders: physics tick ≤ 2 ms on reference
weak PC, ≤ 4 ms on mid phone (WASM). Spatial hash + chunk caching make
typical template games (≤ 100 dynamics) cost < 0.3 ms. No allocation in the
tick hot loop (pooled vectors, proven by allocation-counting test).
