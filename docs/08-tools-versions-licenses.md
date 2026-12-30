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
| fast-check | 5.0.1 | MIT | npm / dubzzz | Property-based tests (TS side: command inverse, projection mirror, serialization); in `tools/devtools` and root devDependency from stage 01 | 01, 09 |
| pixelmatch | 8.0.0 | ISC | npm / mapbox | Golden-screenshot diffing (threshold 0.1, max 0.1% differing px, docs/09) | 02, 08, 09 |
| pngjs | 7.0.0 | MIT | npm | PNG decode for screenshot diff | 02, 08, 09 |
| sharp | 0.35.6 | Apache-2.0 | npm / lovell | Dev-time image resize/convert checks (shipped processing is Rust) | 11 |
| free-tex-packer-core | 0.5.0 | MIT | npm / odrick | Reference atlas packer during dev; shipped packer is Rust (docs/06) | 11 |
| @sveltejs/ts-content-mapper | 0.2.2 | MIT | npm / sveltejs | Required content mapper for svelte-check under TypeScript 7 (frontend typecheck) | 00+ |
| @types/node | 26.6.12 | MIT | npm / DefinitelyTyped | Node type definitions for Vite/Vitest config + tests | 00+ |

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

## Core stack pins (pinned at stage 00, 2026-12-26)

Checked against npm/crates.io/GitHub releases on 2026-12-26, then pinned
exactly in `package.json`, `package-lock.json`, `rust-toolchain.toml` and
`Cargo.lock`.

| Tool | Pin | Licence | Role |
|------|-----|---------|------|
| Rust (stable) | 1.101.0 (2026-12-24 release, `rust-toolchain.toml`; components rustfmt/clippy; target wasm32-unknown-unknown) | MIT/Apache-2.0 | All heavy cores (docs/01) |
| Tauri | crate `tauri` 2.13.1 + `tauri-build` 2.8.1; CLI `@tauri-apps/cli` 2.13.1; `@tauri-apps/api` 2.13.0 | MIT/Apache-2.0 | Desktop shell + export wrapper |
| Svelte | 5.63.0 | MIT | UI layer only |
| Svelte Vite plugin | `@sveltejs/vite-plugin-svelte` 7.4.0 | MIT | Svelte compilation in Vite |
| svelte-check | 4.8.2 | MIT | Frontend typecheck gate (with TS7 content mapper) |
| `@tsconfig/svelte` | 5.0.9 | MIT | Svelte TS config base |
| TypeScript | 7.1.2 | Apache-2.0 | UI + runtime shell |
| Vite | 8.4.6 | MIT | Frontend build |
| Node.js | 24 (CI `actions/setup-node` node-version 24) | MIT | Frontend build/test runtime |
| Vitest | 5.1.2 (root devDependency; also in `tools/devtools`) | MIT | Frontend unit tests |
| wasm-pack / wasm-bindgen | 0.15.2 / matching (added when WASM build lands) | MIT/Apache-2.0 | Rust → WASM runtime core |
| CodeMirror 6 | codemirror 6.0.2, @codemirror/state 6.7.6, @codemirror/view 6.44.5, @codemirror/lang-javascript 6.2.5 (pinned exact, stage 19; grammar in its own lazy chunk) | MIT | Direct-code editor, lazy-loaded |
| Vazirmatn font | v33.003 | SIL OFL 1.1 | Persian UI + games |
| Inter font | v4.1 | SIL OFL 1.1 | Latin UI |

## Bundled fonts (stage 00)

| Font | Version | Licence | Source | Files |
|------|---------|---------|--------|-------|
| Vazirmatn variable | v33.003 (2026-12-25 check) | SIL OFL 1.1 | https://github.com/rastikerdar/vazirmatn/releases/tag/v33.003 | `public/fonts/Vazirmatn-Variable.woff2`, `public/fonts/OFL-Vazirmatn.txt` |
| Inter variable | v4.1 (2026-12-25 check; Latin/Latin-1/punctuation/arrows subset v4.1 by fontTools 4.46.0 on 2026-12-27, 352 KB -> 103 KB raw, variable axis kept) | SIL OFL 1.1 | https://github.com/rsms/inter/releases/tag/v4.1 | `public/fonts/Inter-Variable.woff2`, `public/fonts/OFL-Inter.txt` |

## Rust crates (pinned exact at first use, stage 00)

| Crate | Version | Licence | Used for | Stage |
|-------|---------|---------|----------|-------|
| serde | 1.0.230 | MIT/Apache-2.0 | IR serialization (derive) | 00+ |
| serde_json | 1.0.157 | MIT/Apache-2.0 | Versioned project JSON | 00+ |
| thiserror | 2.0.24 | MIT/Apache-2.0 | Typed errors (no panics on user data) | 00+ |
| proptest (dev) | 1.12.0 | MIT/Apache-2.0 | Property tests: command inverse, serialization round-trip, validation totality | 01 |
| criterion (dev) | 0.8.2 | MIT/Apache-2.0 | Physics tick benchmarks (docs/10 budgets) | 05 |
| png | 0.18.1 | MIT/Apache-2.0 | Decode/encode PNG for export atlas packing | 08 |
| base64 | 0.23.1 | MIT/Apache-2.0 | Encode output bundle for the WASM bridge (same length-prefixed JSON protocol) | 08 |
| crc32fast | 1.5.6 | MIT/Apache-2.0 | CRC32 for deterministic stored-zip export | 08 |
| keyring | 3.6.3 | MIT/Apache-2.0 | OS keyring storage for the user's own AI provider key (desktop shell) | 09 |
| sha2 | 0.11.3 | MIT/Apache-2.0 | SHA-256 content hashing for project save/zip dedupe, imported asset dedupe | 10, 11 |
| image | 0.25.10 | MIT/Apache-2.0 | Decode PNG/JPG/WebP/GIF + frame timing for Rust asset import pipeline (shipped); lossless WebP export atlas encode (stage 43) | 11, 43 |
| rayon | 1.12.0 | MIT/Apache-2.0 | Parallel native batch import (wasm build is sequential) | 11 |

Tauri's transitive Rust dependencies are pinned in `Cargo.lock` (committed).

Planned crates (add exact version + licence in the stage that first uses them):
`image`, `rayon`, `zip`, `sha2`, `criterion`, `keyring`, `reqwest`.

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
