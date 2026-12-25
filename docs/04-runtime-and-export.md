# 04 — Runtime and export pipeline

## One runtime, everywhere

The exported game and the editor preview run the **same runtime bundle**:
Rust simulation core compiled to WebAssembly (`pixia-runtime-wasm`) + a thin
TypeScript shell (boot, WebGL2/Canvas2D rendering, WebAudio, input). Editor
Play, HTML5 export, desktop export and Android export differ only in the
wrapper around that bundle. Behaviour drift between "plays in editor" and
"plays exported" is therefore a build bug, not a platform mystery.

## Runtime bundle contents (HTML5 export)

```
my-game-html5/
  index.html        # boot page, fa/en aware, loading bar, creator line
  game.js           # TS shell, minified (budget ≤120 KB gzip)
  game.wasm         # Rust simulation core (budget ≤600 KB gzip, docs/10)
  data.json         # compiled IR (baked scenes, behaviours compiled)
  assets/           # packed atlases (webp/png), audio (ogg/mp3), fonts subset
  manifest.json     # title, icons, orientation, offline cache list (PWA-ready)
  README.txt        # how to run/host, credits incl. asset licences
```

- Runs from `file://` double-click **and** any static host; no server, no
  account, no network. Relative paths only. Works offline after first load.
- Also exportable as a single `.zip` with identical contents (itch.io-ready,
  stage 42) and as one self-contained `.html` when assets are small enough
  (≤ 8 MB total, base64-inlined, with a clear size warning when not).
- Desktop export wraps the same bundle in a Tauri shell (Windows `.exe` +
  installer, Linux AppImage, macOS `.app`/dmg) — stage 40. Android wraps in
  a Tauri-mobile/WebView shell with touch controls — stage 41. Neither is a
  rewrite; both reuse the bundle byte-for-byte where the platform allows.

## Compiler (pixia-compiler, Rust)

Input: validated IR. Output: runtime bundle data. Steps, each timed and
reported in the export dialog (users see progress, not a hang):

1. Validate (errors block, warnings listed with fix links into the editor).
2. Bake scenes: resolve prefabs, flatten overrides, chunk tilemaps, build
   spatial hashes, precompute autotile results.
3. Compile behaviours: card graphs + sentences → compact instruction lists;
   user code scripts → bundled JS with source maps stripped in release.
4. Pack assets: sprite atlases (Rust packer, docs/06), audio transcode to
   ogg+mp3 fallback, font subsetting to used glyphs (fa+en), image resize to
   max needed resolution per quality tier.
5. Strip: unused assets/animations/variables removed; report shows what was
   stripped and final sizes per category.
6. Emit bundle + size report + licence/credits file generated from
   `assets/licenses.json`. Export is atomic: failure leaves no half folder.

Compiler determinism: same IR + same Pixia version ⇒ byte-identical bundle
(except embedded build timestamp, which is excluded from hashing). Golden
export tests in CI enforce this (docs/09).

## Runtime systems

| System | Responsibility | Notes |
|--------|----------------|-------|
| Loop | Fixed-step 60 Hz simulation, render interpolation, spiral-of-death clamp | docs/05 |
| Renderer | WebGL2 batched sprites/tilemaps/particles, Canvas2D fallback | One atlas = one draw call per layer where possible |
| Camera | Follow, lookahead, deadzone, shake, bounds, zoom, split for local 2P | Stage 15/46 |
| Physics | Platformer + top-down motors, AABB/circle collision, layers/masks, triggers | Rust/WASM, docs/05 |
| Animation | State machines, frame events, blending by crossfade for UI only | Stage 13 |
| Behaviours | Instruction interpreter + sandboxed user JS | Deterministic; no Date/Math.random leaks |
| Audio | WebAudio graph: music crossfade, SFX pool, volume buses, mute on blur | Stage 16 |
| Input | Keyboard, touch (virtual joystick/buttons), gamepad, rebindable | Stage 44 |
| UI/HUD | Widget tree, variable bindings, fa/en + RTL in games too | Stage 17 |
| Save | localStorage/IndexedDB slots, versioned, export/import save file | Stage 28 |
| Particles | Pooled, capped, quality-scaled | Stage 26 |

## Loading and first-frame experience

Exported games show a friendly loading screen (game title, animated bar,
«در حال بارگذاری…») within 100 ms, stream assets by scene (first scene
first), and reach interactive in ≤ 2 s on a mid phone for template-sized
games. A game that shows a blank white page is a bug. Audio starts only
after first user gesture (browser policy) with a clear «برای شروع بزن» state.

## Quality tiers (weak devices)

Auto-detected + user-overridable in-game: High / Medium / Low controlling
particle counts, shadow/glow effects, render resolution scale (1.0/0.75/0.5),
and atlas resolution. Simulation is identical across tiers — only visuals
scale. A Low-tier game is the same game, still beautiful, still 60 fps.

## Export dialog UX

Three primary choices: «وب (HTML5)», «کامپیوتر», «اندروید» (later stages).
Then: name, icon picker, quality default, one big Export button, live
progress with per-step checkmarks, final size + "اجرا کن" (run it now) +
"پوشه رو باز کن". Errors in plain fa/en with the exact fix. No export jargon
in the beginner path; details fold for power users.
