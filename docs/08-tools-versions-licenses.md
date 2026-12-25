# 08 — Tools, pinned versions, licences, downloaded tooling

Owner directive (2026-12-25): if a useful skill/tool exists, download it.
This doc is the registry. Every tool Pixia uses is listed with source,
version, licence and where it is used. Adding a tool = adding a row here in
the same commit. Unlisted dependencies are forbidden.

## Already downloaded and installed (2026-12-25, by Moz)

Installed into `tools/devtools/` in this repo (`package.json` +
`package-lock.json` committed, `node_modules/` gitignored — run
`npm ci` there to reproduce). Playwright Chromium headless shell downloaded
to the local Playwright cache. These are **dev/test tools for the building
agent**; none ship inside exported games.

| Tool | Version | Licence | Source | Used for | Stage |
|------|---------|---------|--------|----------|-------|
| @playwright/test | 1.66.1 | Apache-2.0 | npm / microsoft/playwright | Screenshot tests, automated playtest of HTML5 export in real Chromium, visual gate evidence | 08, 09, 31 |
| Playwright Chromium headless shell | 1260 (bundled w/ 1.66.1) | BSD-style (Chromium) | Playwright CDN | Headless browser for the above | 08 |
| Vitest | 5.1.2 | MIT | npm / vitest-dev | Frontend unit tests | 00+ |
| fast-check | 5.0.1 | MIT | npm / dubzzz | Property-based tests (TS side: command inverse, serialization) | 01, 09 |
| pixelmatch | 8.0.0 | ISC | npm / mapbox | Golden-screenshot diffing | 09 |
| pngjs | 7.0.0 | MIT | npm | PNG decode for screenshot diff | 09 |
| sharp | 0.35.6 | Apache-2.0 | npm / lovell | Dev-time image resize/convert checks (shipped processing is Rust) | 11 |
| free-tex-packer-core | 0.5.0 | MIT | npm / odrick | Reference atlas packer during dev; shipped packer is Rust (docs/06) | 11 |

Downloaded agent skills (MIT, obra/superpowers @ 522986da, 2026-12-11,
downloaded and reviewed 2026-12-25): `systematic-debugging`,
`test-driven-development`, `verification-before-completion`. Only these
three are relevant to building Pixia; the rest of the pack
(subagent/worktree workflows) conflicts with the no-subagents rule.
Builder installs them on Moz3 (not vendored in this repo):
`git clone --depth 1 https://github.com/obra/superpowers` then copy those
three `skills/<name>/SKILL.md` folders into `.opencode/skills/` locally,
keeping the MIT licence file. Load `systematic-debugging` before guessing
at bug causes and `verification-before-completion` before claiming done.

Downloaded CC0 art (vendored in `assets-cc0/kenney-match3/`, 19 files,
436 KB): Kenney starter-kit sprites, art CC0, kit code MIT (not shipped).
Source: github.com/KenneyNL/Starter-Kit-Match-3 @ 4ddb3d2a. See
`assets-cc0/SOURCE.md`. Kenney's catalogue (kenney.nl) states all asset-page
packs are CC0, free for commercial use, no attribution required — stage 51
expands the library pack by pack with per-pack licence records.

## Core stack pins (stage 00 re-checks latest, then pins exactly)

| Tool | Pin target | Licence | Role |
|------|-----------|---------|------|
| Rust (stable) | latest stable at stage 00, recorded in `rust-toolchain.toml` | MIT/Apache-2.0 | All heavy cores (docs/01) |
| Tauri | 2.x (CLI @tauri-apps/cli 2.13.1 checked 2026-12-25) | MIT/Apache-2.0 | Desktop shell + export wrapper |
| Svelte | 5.63.0 (checked 2026-12-25) | MIT | UI layer only |
| TypeScript | 7.1.2 (checked 2026-12-25) | Apache-2.0 | UI + runtime shell |
| Vite | 8.4.6 (checked 2026-12-25) | MIT | Frontend build |
| wasm-pack / wasm-bindgen | 0.15.2 / matching | MIT/Apache-2.0 | Rust → WASM runtime core |
| CodeMirror 6 | latest 6.x at stage 19 | MIT | Direct-code editor, lazy-loaded |
| Vazirmatn font | latest release at stage 02 | SIL OFL 1.1 | Persian UI + games |
| Inter font | latest release at stage 02 | SIL OFL 1.1 | Latin UI |

## Rust crates (add exact versions when first used, same commit)

`serde`/`serde_json` (IR serialization), `thiserror` (typed errors),
`image` (decode/encode), `rayon` (parallel asset work), `zip` (export
packaging), `sha2` (asset hashing), `proptest` (property tests),
`criterion` (benchmarks), `keyring` (OS keyring for AI key), `reqwest`
(AI provider calls, rustls). All MIT/Apache-2.0 family; verify per crate in
the stage that adds it and record version+licence in this table.

## Evaluated and rejected (with reason, do not re-add silently)

| Tool | Why not |
|------|---------|
| Electron | RAM/binary size vs Tauri; violates weak-PC budget |
| Phaser / PixiJS as runtime | Good engines, but runtime simulation must be Rust/WASM deterministic + shared with editor; adopting them splits the core (docs/01/04). Their docs remain design references |
| Rapier2D | docs/05: game-feel platformer needs custom controller anyway; size + determinism |
| Matter.js / Planck | JS physics = second simulation implementation; drift risk |
| TexturePacker (paid) | free-tex-packer-core (MIT) covers dev need; shipped packer is Rust |
| Aseprite (paid) | Piskel (Apache-2.0) is the open reference for the built-in pixel editor |
| Tiled as editor dependency | GPL editor; Pixia imports `.tmx` format (stage 48) without embedding Tiled |
| LDtk as dependency | MIT, fine format; import support stage 48, not a runtime dep |
| Any asset pack without a recorded licence | docs/06 law |

## Reference implementations to study (not dependencies)

Piskel (pixel editor UX, Apache-2.0), LDtk/Tiled (tilemap formats),
Kenney starter kits (template feel, CC0 art), Godot 2D docs (node/component
ergonomics), Construct/GDevelop (beginner UX — what to beat, not copy).
Study, then write original Pixia code. Never paste code without licence
compatibility + attribution recorded here.

## Reproducing the downloaded tooling

```
cd tools/devtools && npm ci
npx playwright install chromium-headless-shell
```

CI uses the same pins. Tool upgrades are their own commit with changelog
line + full test run; never ride along silently inside a feature stage.
