# Pixia 1.0.0 — postmortem (stage 59)

## What shipped
- One IR + Command Bus in Rust; deterministic Rust/WASM simulation; Svelte 5 UI;
  Tauri 2 desktop shell; standalone offline HTML5 export with PWA, single-file
  HTML, itch.io zip, desktop/Android wrapper bundles (unsigned, honest).
- Five complete playable templates + Versus Arena mini-template; editors for
  scene/tiles/behaviour/sentence cards/UI/audio/animation/pixel art/assets/
  story/save map/mobile touch/locales/effects/enemies; in-tool agent with
  confirm gates, playtest-fix loop, whole-game planner, eval suite; mods v1
  data-only; external map import (Tiled/LDtk/Godot subset); accessibility,
  remapping, gamepad, localization string table, local 2-player + leaderboard.

## What broke / lessons
- Headless golden screenshots are sensitive to timing; fixed by frozen-runtime
  captures and moving timing-sensitive checks into Rust playtests.
- macOS CI runner occasionally sits queued and is cancelled; re-running the
  failed job completed green (documented in PROGRESS).
- Binary WASM artifacts must be rebuilt after rustfmt and never opened as text.
- Full local desktop/Android installers cannot be built on moz2 (gtk/webkit
  and Android SDK missing); CI matrix validates wrappers, signing stays manual.
- Font glyph-level subsetting was replaced by documented per-language fallback
  chains and full OFL fonts; candidate for v1.1.

## What users need next (v1.1 candidates, no promises)
- Signed installers + Play Store/itch release pipeline on a machine with toolchains.
- Real audio transcode (ogg/mp3) per tier and WOFF2 glyph subsetting.
- More Tiled/LDtk/Godot coverage (infinite maps, Godot tilemaps, autotile).
- Online template sharing/mod repository with moderation; cloud sync optional.
- Deeper local multiplayer split rendering and touch zones for player 2.
- Feedback: GitHub Issues (fa/en welcome) on khiyarusa/Pixia; security via advisory.
