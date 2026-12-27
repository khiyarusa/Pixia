# 03 — Data model: project, scene, entity, component

## Project file

A Pixia project is a folder (git-friendly, human-diffable):

```
my-game/
  project.pixia.json     # IR, versioned schema, pretty-printed, stable key order
  assets/                # sprites, tilesets, sounds, music, fonts (user + library copies)
  assets/licenses.json   # per-asset source + licence record (docs/06)
  history.json           # last-session undo history (bounded)
  .pixia/cache/          # regenerable: atlases, thumbnails (gitignored)
```

- `project.pixia.json` carries `schemaVersion`, `pixiaVersion`, project meta
  (name fa/en, author, icon, orientation, base resolution), and the tables
  below. Stable serialization: sorted keys, deterministic float formatting —
  the same IR always produces byte-identical JSON (property-tested, docs/09),
  so diffs and golden tests mean something.
- Autosave writes atomically (temp + rename) every 20 s of dirty state and on
  every transaction burst end. A crash loses at most seconds, never the file.
- Opening a project validates IR fully before showing the editor; validation
  errors open a repair screen with plain-language fixes, never a dead app.

## Tables (all keyed by stable Id)

| Table | Contents |
|-------|----------|
| `scenes` | Ordered scenes (levels/menus), each: name, size, background, gravity profile, layers, entity instances, tilemap data, camera settings, music |
| `prefabs` | Reusable entity templates; instances override per-field, overrides tracked explicitly |
| `assets` | Sprite/tileset/sound/music/font records: path, kind, licence ref, slicing/animation data |
| `animations` | Frame lists, FPS, loop mode, events on frames, state machines |
| `behaviours` | Behaviour card graphs + sentence-builder forms + code scripts, attached to prefabs/entities |
| `variables` | Global + per-scene variables: name fa/en, type (number/bool/text/list), default, save-persistence flag |
| `uiScreens` | HUD/menus: widget tree (text, button, bar, image, joystick), anchors, bindings to variables |
| `dialogues` | Dialogue trees, quest definitions, inventory item definitions (stage 27) |
| `inputMap` | Actions (jump/left/fire…) bound to keys/touch zones/gamepad, rebindable in exported game |
| `settings` | Export targets, quality defaults, language defaults, AI preferences (never the API key) |

## Entity + component model

An entity is an Id + name + transform + a set of components. Components are
typed Rust enums in IR; the editor shows them as friendly cards, code sees
them as typed objects. Core components (catalogue with fields in docs/14):

- `Transform { x, y, rotation, scaleX, scaleY, flipX, flipY }` — always present
- `Sprite { asset, frame, tint, opacity, sortingLayer, orderInLayer }`
- `AnimationPlayer { stateMachine, currentState, speed }`
- `Body { kind: static|kinematic|dynamic, shape: aabb|circle|capsule, size, offset }`
- `PlatformerMotor { moveSpeed, jumpPower, coyoteTime, jumpBuffer, maxFall }`
- `TopDownMotor { moveSpeed, acceleration, friction }`
- `Health { max, current, invincibleTime, onDeath }`
- `Damage { amount, knockback, team }`
- `Collectible { variable, amount, respawn }`
- `Spawner { prefab, interval, maxAlive, area }`
- `CameraTarget { weight, lookahead }`, `Parallax { factor }`
- `SoundEmitter { clip, volume, loop, spatial }`
- `Behaviour { behaviourId }` (cards/sentences/code)
- `Tag { tags[] }` for queries («همهٔ دشمن‌ها» / all enemies)

Rules: one component of each kind per entity (except Tag/Behaviour), component
removal is a command with inverse, prefab override of a component field is
stored as an explicit override entry so "reset to prefab" always works.

## Tilemaps

- Layers: ground (visual+collision), decoration (visual), collision-only,
  foreground (visual, in front). Each layer: tile size, sparse chunked storage
  (32×32 chunks, only non-empty chunks stored), tileset ref, autotile rules.
- Tiles carry properties: solid, one-way, slope kind, hazard, ladder, ice,
  conveyor speed, custom tag. Collision derives from tile properties + entity
  bodies (docs/05); painting a solid tile is painting collision, visibly.
- Autotile: neighbour-bitmask rules per tileset, previewed live while painting,
  recomputed in Rust (fast enough for 10k-tile fills without a hiccup).

## Coordinates and units

- World units = pixels at base resolution (default 960×540, configurable
  640×360…1920×1080). Origin top-left of scene, y down (screen-natural for
  beginners; physics signs documented in docs/05 so nobody guesses).
- Editor zoom 10%–800%, pixel-perfect rendering at integer zooms for pixel art
  (`image-rendering: pixelated`, nearest-neighbour in WebGL).
- Angles in degrees in UI, radians in IR. Colours as `#rrggbb` + opacity.

## Invariants (validation, docs/09 property tests)

1. Every referenced Id exists; no dangling references after any command.
2. Ids unique, never reused; prefab instance overrides reference real fields.
3. Scene has exactly one active camera configuration; spawn point exists if
   the template requires one.
4. Animation frames reference existing sprite frames; state machine states
   reference existing animations.
5. Variable names unique per scope; behaviour references resolve.
6. Tile chunks within scene bounds; tileset tile indices in range.
7. Export-blocking errors vs warnings are distinct: errors stop export with
   a fix-it list; warnings export with a visible report.

## Versioning and migration

`schemaVersion` bumps on any IR shape change. Each bump ships: migration
function, golden old-project fixture, migration test, and a changelog line in
PROGRESS.md. Migrations are pure Rust, total (never panic on old data), and
preserve user content; anything un-migratable becomes a warning with the data
kept in a `legacy` bag, never silently dropped.

### Schema 7 — direct-code scripts and gameApiVersion (stage 19)

- New root field `gameApiVersion` (currently `1`). Projects missing it
  (schema ≤ 6) migrate to `1`; unknown versions are rejected by validation
  with a typed error. Game API changes bump `GAME_API_VERSION` and ship a
  migration note here.
- `Behaviour` gains an optional `script: { language: "js" | "ts", source }`
  (max 32 KiB, no NUL bytes, non-empty). Cards and scripts coexist on the
  same behaviour; the compiler bakes the stripped runnable JavaScript plus
  `apiVersion` into `BakedScript`.
- TypeScript is a documented typed subset: `interface` / `type` aliases are
  removed, parameter/return/variable annotations and `as` casts are stripped
  preserving line numbers; `enum` / `namespace` / `declare` fail compilation
  with a friendly error. Runtime scripts always execute in a sandboxed Web
  Worker with network globals removed; actions ride the same typed
  `BehaviourAction` schema as cards through the Rust engine.
