# PROGRESS — Pixia evidence ledger

A stage counts as done only with: pushed commit + green CI + evidence entry
here (+ screenshots for visual stages). Newest first.

## Release fix — real artifacts, evidence, disk (2026-12-31)

- Disk cleanup on moz2: before `1.1G` free (`98%` used), deleted only rebuildable
  `target/debug` (~4.9G) and `target/wasm32-unknown-unknown` (~203M); after
  `6.1G` free (`84%` used). `node_modules`, `screenshots/`, Playwright cache and
  all Blockia files untouched.
- Release artifacts rebuilt on GitHub Actions (`release-matrix.yml` run
  `52879181771` green on ubuntu/windows/macos): `pixia-1.0.0-html5.zip`
  (4,628,113 bytes, sha256 `79202c73…`) is a real standalone offline HTML5
  bundle of the editor/runtime — one self-contained `index.html` (7,131,043
  bytes; embedded WASM cores, fonts, media, templates) verified from `file://`
  with network offline: home opens, template plays with ticks, and HTML5 export
  completes with zero console errors. Unsigned desktop artifact
  `pixia-1.0.0-desktop-wrapper-unsigned.zip` (4,560,212 bytes, sha256
  `f7dcf9e9…`) is the existing desktop matrix's Tauri 2 wrapper bundle for the
  sample game (source wrapper + byte-identical HTML5 core); it is not a compiled
  installer and is labelled unsigned.
- New stage 50/52/56 fa/en screenshots captured from the real running UI and
  committed: `screenshots/tutorial-{fa,en}-1280x800.png` (`?tutorial=1`),
  `screenshots/help-{fa,en}-1280x800.png` (`?help=1`),
  `screenshots/light-theme-{fa,en}-1280x800.png` (`?theme=light`), captured and
  pixel-checked by `scripts/release_shots.mjs` in CI.
- Evidence rows 41–48 now cite the real green CI run ids on main; rows 49–59 cite
  commit `17b98c1` + fixes, green CI `52874356565`, and per-stage evidence /
  screenshot references. Honest limits unchanged: signed installers/store
  publishing owner-side, external CC0 downloads deferred, font subsetting
  fallback chains.

## Stages 49–59 — Hardening, onboarding, docs, release (2026-12-31)

- Stage 49: stage49_hardening.rs stress (100 scenes/10k entities/500x500 maps, 1.14s) + 400-case fuzz corpus; nightly workflow.
- Stages 50–52: Tutorial overlay (query-gated, resumable, reduced-motion, share card), curated CC0 pack manifest + licence CI check, offline HelpPanel fa/en search + Vitest.
- Stages 53–56: updater/crash-scrub Rust tests, security audit doc + disclosure, measured perf report + CPU-throttle probe, light theme + token/contrast audit.
- Stages 57–59: 1.0.0 version bump, release checklist, manifest/checksums, presskit + site pages, postmortem + fa/en announcement, final tag.
- Honest limits: signed desktop/Android installers and store publishing need owner toolchains; external CC0 download packs deferred; font glyph subsetting remains fallback chains; new stages 49–59 UI overlays are query-gated and existing full fa/en goldens remain clean.

## Stage 48 — Import from Tiled, LDtk, Godot scenes (basic) (2026-12-31)

- Rust external-map parsers in `pixia-commands::format_import` (total over
  malformed input, 8 MB cap, 500×500 grid clamp, ≤1000 objects): Tiled `.tmx`
  layers/CSV data/objects/skipped infinite+image+group+compressed features;
  LDtk JSON tileSize/levels/IntGrid+__grid/Tiles/Entities with skipped extra
  levels/layer types; Godot `.tscn` Node2D/Sprite2D/TileMap subset with
  positions and skipped script/resource/unsupported nodes; each returns fa/en
  report, skipped list and licence reminder.
- Core request `importFormat` parses then builds a fresh validated project
  through the Command Bus (RenameScene, ResizeScene, PaintTiles, CreateEntity
  per object with static Body+Tag) and returns snapshot + report JSON.
- Editor: Asset import dialog gains «ورود نقشه از Tiled / LDtk / Godot» file
  input (.tmx/.ldtk/.tscn), replaces current project and shows fa/en report +
  licence reminder; TS bridge/core DTO wired.
- Tests/evidence: `stage48_import.rs` golden fixtures per format + 200-case
  garbage fuzz + malformed corpus never panic; Playwright stage 48 imports
  real TMX (fa report 2 entities/5 tiles) and LDtk (en report 1 entity/3
  tiles), verifies project replacement through core; screenshots
  `import-format-{fa,en}-1280x800.png`; full goldens clean; budgets OK
  (dist 5.09 MB).

## Stage 47 — Modding and plugin API (data-first) (2026-12-30)

- Code commits `4d06100` + fix `7182d57`; CI run `52863473082` green.
- Rust mod core (`pixia-export`): `mod_template_json` builds deterministic
  data-only manifest format v1 (id/name/author/licence/min 1.0.0/max 1.x/
  gameApiVersion 1/data scenes+assets+behaviours+variables), rejects script
  behaviours and unlicensed packages; `validate_mod_json` enforces 512 KB cap,
  manifest fields, licence, version compatibility, forbidden executable keys
  (script/code/eval/exec/sourceCode), path traversal guard and max 256 data
  entries; `build_mod_bundle` writes deterministic zip with mod.json and
  README-fa/README-en; export target `mod` wired through WASM/handle request.
- Editor: Export dialog project section gains «گرفتن قالب ماد» / Export mod
  template download (compressed zip with manifest + fa/en instructions);
  Playwright exports real mod zip and verifies contents/licence/data tables.
- Exported game mod loader: top-bar Mods panel fa/en with file input,
  installed list/clear, plain fa/en error messages; validates version/licence/
  format/forbidden code/unsafe paths in JS before installing; persists mods in
  localStorage per game; applies variable overrides to baked data and live
  WASM variables on boot; root data-mod-* diagnostics. Malicious code-bearing
  mod rejected without installing; good edited mod (coins=42) persists,
  applies through WASM and shows in runtime data.
- Tests/evidence: `stage47_mods.rs` (good template validates; missing licence,
  version mismatch, nested script, path traversal, malformed/huge JSON all
  rejected without panic); Playwright stage 47 checks editor mod template zip,
  good mod load/persist/override, plain error for code mod, clear mods;
  screenshots `mods-{fa,en}-1280x800.png`; full goldens suite clean; budgets OK
  (largest JS 101.4 KB gzip, dist 5.03 MB).

## Stage 46 — Local multiplayer and leaderboards (2026-12-30)

- Code commit `371ef09`; CI run `52856518681` green (docs, rust fmt/clippy/tests + WASM freshness, frontend build/budgets/Playwright goldens, android-matrix, desktop matrices).
- Deterministic dual input streams: physics `SimEntity.player_slot` + separate
  `input_p2` edge state and per-entity motor/topdown/ladder input selection;
  runtime ABI 18 adds `pixia_runtime_set_input_p2`; engine tracks p2 prev mask
  and scores pickups into `p1_score`/`p2_score` by colliding player slot;
  shared-screen camera blends both players and fits zoom to frame both.
- Replay format v2: `ReplayV2 { formatVersion:2, seed, tickHz, inputs:[[p1,p2]] }`
  recorded/exported by engine; Rust test replays a fresh engine from JSON and
  compares tick hash + state bits identically.
- Versus Arena mini-template built through the Command Bus
  (`arena_template`, committed `templates/arena/project.json`): two top-down
  players (tags player/player2, distinct tints), 6 collectible coins, shared
  goal, p1_score/p2_score variables; wired to `?template=arena` and session;
  Rust playtest steers both players, completes the round at the goal and
  records scores; shared camera framing math helper `frame_two_players` tested
  (center/clamp/zoom fit/close/far).
- Exported shell: detects dual players, keyboard split defaults (P1 arrows +
  Space/Z/Shift/X/C, P2 WASD + F/Q/G/H), P2 gamepad movement/jump/dash and
  p2 input mask sent each tick, debug attrs `data-dual-player`,
  `data-input-mask-p2`; split layout option in accessibility panel
  (`split-screen` class + divider/P1|P2 marker); local leaderboard panel
  (fa/en) with named scores, localStorage per game, FNV integrity hash,
  display sort/top-10 and tampered-entry rejection, exposed via top-bar
  trophy button; frozen-frame query for deterministic golden captures.
- Tests/evidence: `stage46_multiplayer.rs` (dual input independence,
  replay v2 JSON roundtrip/hash/state, arena round win + scores, framing
  math); Playwright stage 46 checks arena template in editor/export data,
  dual keyboard masks driving both players, split layout toggle, leaderboard
  save/list fa/en and tamper rejection after reload; screenshots
  `arena-{fa,en}-1280x800.png`, `leaderboard-en-1280x800.png`; full goldens
  suite clean; budgets OK (largest JS 101.4 KB gzip, dist 5.01 MB).

## Stage 45 — Game localization system (2026-12-30)

- Code commit `36f9488`; CI run `52845948647` green (docs, rust tests/WASM freshness, frontend build/budgets/Playwright goldens, android-matrix, desktop matrices).
- IR schema v19 adds bounded `LocaleEntry` string table (`Project.strings`,
  max 500 keys, 64-char ASCII key rule, 500-char fa/en columns, duplicate/
  control-char validation), migration 18→19, bridge DTO/validators and
  compiler baked data; commands `SetStrings` (inverse/undo/no-change/events)
  and `ExtractStrings` (scans UI widgets, dialogue nodes/choices, quest
  names/steps, item names/descriptions and NPC prompts into stable keys
  `ui.<screen>.<widget>`, `dialogue.<id>.node.<id>`, `dialog.<id>.choice.<id>`,
  `quest.<id>.name|step.<n>`, `item.<id>.name|desc`, `npc.<id>.prompt`,
  preserving existing edits and filling empty sides; inverse restores).
- Editor: lazy «ترجمه» / Locale rail panel (real SVG globe, fa/en) with
  string table count, Extract game text and New string buttons, live search,
  key/fa/en editors, delete, missing-translation warning list/count and
  human copy; canvas share stays 1.00; every edit is one undoable Command Bus
  transaction. Behaviour/Enemies panels also lazy-loaded to keep index chunk
  <=120 KB gzip (now 101.4 KB).
- Runtime localization: exported shell resolves contextual string-table keys
  for UI widgets, dialogue nodes/choices, quest names/steps, item names/descs
  and NPC prompts (fallback to fa/en IR text), switches language live in menu
  and IR settings, formats numbers/plurals per language (`formatNumber` fa
  Persian digits + ٬/٫, en comma/period, localizedPlural) and wraps dynamic
  names/numbers in Unicode bidi isolates (menu, dialogue speaker/choices,
  quest counts, inventory counts, win coins); root exposes data-language and
  data-locale-entries.
- Fonts/localization manifest: manifest records languages fa/en, default fa,
  extract count, per-language font stacks (`fa`: Vazirmatn→Inter→system,
  `en`: Inter→Vazirmatn→system), font file paths and Persian glyph support;
  exported CSS declares matching html[lang] fallback chains. Honest limit:
  full OFL woff2 fonts are embedded (glyph-level subsetting remains a
  documented future optimization; Persian glyphs are covered by Vazirmatn).
- Templates: Rust test confirms all five shipped templates have complete
  fa/en copy on UI/dialogue/quests/items and extraction yields zero missing
  translations.
- Tests/evidence: `stage45_commands.rs` (SetStrings/ExtractStrings undo/
  validation/schema-19, extraction coverage, template bilingual audit);
  Playwright stage 45 checks Locale panel empty→extract (27 strings)→
  add/missing warning→fill→edit start key→export→real runtime shows edited
  fa «بزن بریم!» and en "Let's play!", manifest font stacks + CSS chain,
  zero errors; screenshots `locale-{fa,en}-1280x800.png`; full goldens suite
  clean; budgets OK (largest JS 101.4 KB gzip, dist 4.99 MB).

## Stage 44 — Accessibility and input depth (2026-12-30)

- Code commit `a04bbfb`; CI run `52838316303` green (docs, rust fmt/clippy/tests + WASM freshness, frontend build/budgets/Playwright goldens, android-matrix, desktop matrices).
- Exported game accessibility & controls panel (fa/en, real SVG button in the
  game menu): reduce flash/flicker, reduce screen shake, high-contrast HUD,
  larger text, audio captions, colour-blind safe palette (default/protanopia/
  deuteranopia/tritanopia), and remappable keys for left/right/up/down/jump/
  run/dash/fire/interact/pause with press-a-key listening mode and reset;
  settings persist per game in localStorage (`pixia.settings.<game>`) with
  sane defaults; root role/aria-label, canvas aria label, dialogue aria-live
  log, screen-reader labels on menu widgets.
- Photosensitivity flash limiter in Rust runtime (`set_flash_limiter` ABI
  `pixia_runtime_set_flash_limiter`): caps flash alpha to 0.32 and enforces
  ~2 flashes/sec cooldown per entity; exported shell also clamps visual fx
  alpha to 0.12 and drives the limiter from the reduce-flash toggle; Rust
  playtest proves 90 ticks identical simulation hash with limiter on/off.
- Gamepad depth: exported shell maps standard pad left stick + dpad to
  movement, A jump, B/X dash, Start pause, Y interact, right stick aim +
  triggers fire, with menu dpad/A navigation; editor RuntimePreview gamepad
  also drives movement/jump/dash via shared pad codes. Audio captions show
  live SFX names when enabled.
- Editor: colour-blind token presets (`html[data-cb-palette]` Okabe-Ito
  inspired --accent/--good/--bad/--info/--ai) selectable from the lazy Mobile
  panel and applied on boot from localStorage; WCAG AA body text contrast
  checked (>=4.5).
- Tests/evidence: Playwright stage 44 checks shell aria labels, accessibility
  toggles + persistence across reload, palette, key remap saving + driving
  real gameplay input (KeyJ -> input mask bit 1), audio caption from real
  jump SFX, gamepad-only menu start + move+jump mask, editor palette cycling
  + contrast; screenshots `a11y-{fa,en}-1280x800.png`,
  `palette-{fa,en}-1280x800.png`; Rust effects playtest 7/7; full goldens suite
  clean; budgets OK (largest JS 119.9 KB gzip, dist 4.96 MB).

## Stage 43 — Performance optimizer: atlases, compression, tiers (2026-12-30)

- Code commits `d5b78dc` + fix `4194592`; CI run `52830351737` green (docs, rust fmt/clippy/tests/benches + WASM freshness, frontend build/budgets/Playwright goldens, android-matrix, desktop matrices).
- Rust image pipeline (`pixia-export`): lossless WebP encoder (`image` crate
  `webp` feature, pinned in docs/08) automatically encodes the packed atlas
  alongside PNG and ships the smaller one (`assets/atlas.webp` for templates,
  data URI matching mime in game-data.js); atlas packing now skips stripped
  unused sprites, trims empty right/bottom edges and records real efficiency
  percentage, source PNG bytes vs atlas bytes, audio bytes and audio tier
  target estimates in `OptimizerReport` (warnings already record WAV honesty).
- Optimizer report card in ExportDialog fa/en: atlas size/format/efficiency,
  trimmed note, audio bytes and High/Medium/Low target budgets, and
  suggestions (split >2048 atlas, resize >512px textures, compress audio per
  tier, smarter atlas packing, enable low-tier default). The low-tier
  suggestion has a real one-click fix routed through `SetMobileSettings` on
  the Command Bus with Undo; suggestion title/detail are plain fa/en.
- Tiers: exported shell auto-detects tier from device memory, core count,
  Save-Data, coarse pointer and software WebGL renderer, shows
  `data-auto-tier`, supports in-game «کیفیت: کم/زیاد» / Quality button with
  localStorage user override and `?quality=low|high` URL override; type
  changes never touch simulation. Editor RuntimePreview gets «حالت کم» /
  Weak-PC Low tier toggle in the F9 performance overlay plus a visible badge.
- Proof/evidence: Rust test verifies deterministic WebP bytes + RIFF/WEBP
  header, WebP atlas chosen, trim, efficiency, audio tiers, low-tier
  suggestion fix and >8MB warning; runtime playtest
  `tier_changes_never_alter_simulation_hash` proves 180 ticks with particles
  + weather produce identical tick hash and state bits at High vs Low tier
  (and deterministic replay); Playwright stage 43 checks optimizer card
  fa/en, one-click fix undo + mobile toggle, weak-PC preview tier switch with
  F9 draw calls/tick ms, exported game auto-tier + in-game + URL overrides;
  screenshots `optimizer-{fa,en}-1280x800.png`,
  `weak-pc-en-1280x800.png`; criterion bench
  `crates/pixia-export/benches/optimizer.rs` covers WebP encode, icon
  render and compile; full goldens suite clean; budgets OK (largest JS
  119.9 KB gzip, dist 4.94 MB).

## Stage 42 — PWA, itch.io package, single-file HTML (2026-12-30)

- Code commit `5931de0`; CI run `52803800500` green (docs, rust tests/WASM freshness, frontend Vitest/build/budgets/Playwright goldens, android-matrix, desktop matrices incl. macos rerun).
- HTML5 export now ships an installable PWA: `manifest.webmanifest`
  (standalone, fa RTL, orientation/safe-area-aware, 192/512 PNG icons generated
  from the chosen project icon), `icon-192.png`, `icon-512.png`, and a real
  `sw.js` service worker whose cache name is tied to the bundle hash
  (`pixia-game-<12hex>`), precaches every game file and deletes old Pixia
  caches on activate; `index.html` registers it only on http(s) and links the
  manifest/icons.
- Offline + install prompt: exported game menu shows a real install button
  only after `beforeinstallprompt` (never auto-prompts; explicit click calls
  prompt(), `appinstalled` hides it), relocalises fa/en; Playwright verifies
  service-worker registration against a real static server and a full
  reload/boot with `context.setOffline(true)`.
- itch.io + share: zip keeps `index.html` at ZIP root, adds `embed.html`
  responsive wrapper, `ITCH.txt` fa/en root-layout + Butler commands +
  16:9 embed presets (960x540 / 1280x720 / 854x480), manifest embedPresets,
  and OpenGraph/Twitter share metadata (title/description/icon image) in
  `index.html` and single-file HTML.
- Single-file HTML: Export dialog reports single-file size, offers «دانلود
  HTML تک‌فایلی» / Download single-file HTML, and flags a plain fa/en warning
  above 8 MB (report `singleFileBytes`/`singleFileOverLimit` + warning);
  deterministic bytes and offline `file://` boot verified.
- Tests/evidence: Rust `pixia-export` test proves deterministic zip + single
  HTML, PWA files/manifest/sw cache-name hash coupling, ITCH/embed content,
  OG metadata, and >8 MB warning; Playwright stage 42 checks the real export
  files, unzip layout, PWA install prompt fa/en, SW cache name, offline reload,
  single-file download + file:// boot, zero console errors; screenshots
  `export-share-fa-1280x800.png`, `pwa-install-fa-1280x800.png`,
  `pwa-install-en-1280x800.png`; full goldens suite clean; budgets OK
  (largest JS 120.0 KB gzip within 120, dist 4.90 MB).

## Stage 41 — Android export (2026-12-30)

- Code commits `6c196a3` + fixes `a0667ff`, `d7812e2`; CI run `52795659665` green (docs, rust fmt/clippy/tests + WASM freshness, frontend Vitest/build/budgets/Playwright goldens, android-matrix touch smoke, desktop matrices).
- IR schema v18 adds `MobileSettings` (orientation landscape/portrait/auto,
  safe-area notch inset 0–64, default low tier) and editable `touchControls`
  (stable key, joystick/button kind, move/jump/dash/fire/pause/interact action,
  960x540 layout rect, fa/en labels, max 12) with validation, migration 17→18
  in `pixia-store`, `SetMobileSettings`/`SetTouchControls` commands with
  requires/ensures/inverse/undo/events fa/en labels, bridge DTO/validators and
  compiler baked data.
- Editor: new lazy «موبایل» / Mobile rail panel (fa/en, real SVG phone icon)
  with orientation segmented control, safe-area slider, weak-phone low-tier
  toggle, draggable touch layout frame with safe-area guide, add/delete/reset
  controls and X/Y + fa/en label fields; every change is one undoable Command
  Bus transaction; canvas share stays 1.00. ExportDialog enables Android target
  with mobile settings summary, honest unsigned warning/SDK guidance and
  download/run-now.
- Rust Android export (`pixia-export::build_android_bundle`): same HTML5 core
  files byte-identical under `game/` plus Tauri 2 mobile wrapper
  (`android/src-tauri` config/Cargo/mobile entry point, icons, AndroidManifest
  orientation, MOBILE-CHECK.json, ANDROID-REPORT.json with `unsigned:true` and
  `apkBuilt:false`, README-fa/README-en install+signing guidance, size report).
  Same bundle carries mobile/touch data in `data.json`; index viewport uses
  `viewport-fit=cover`.
- Runtime shell: exported game renders real virtual joystick/buttons from IR
  data with pointer capture, multi-touch (move + jump simultaneously), safe-area
  clamping, orientation/safe-area/touch debug attributes, low tier default on
  coarse/weak devices (`?quality=high` override), label relocalisation on
  language toggle, and pause/interact actions.
- Tests/evidence: `stage41_commands.rs` (undo/redo/no-change/validation/
  schema-18 roundtrip); `pixia-export` Android tests prove byte-identical core
  vs HTML5, portrait orientation manifest, safe-area/touch data in data.json,
  unsigned/no-prebuilt-APK honesty and fa/en guidance; new CI job
  `android-matrix` builds `android_sample`, runs `scripts/android_matrix.mjs`
  + headless `scripts/android_smoke.mjs` (phone viewport, multi-touch
  move+jump, low-tier default, zero errors); Playwright stage 41 checks mobile
  panel + undo/drag/add + Android export in the real editor; fa/en screenshots
  `mobile-{fa,en}-1280x800.png`, `export-android-{fa,en}-1280x800.png`,
  `export-android-done-en-1280x800.png`; full goldens suite clean; budgets OK
  (largest JS 119.9 KB gzip, dist 4.89 MB). Honest limits: Android SDK/APK
  signing is unavailable on moz2, so no signed APK/AAB is produced locally;
  the CI job and docs give the exact build/sign path.

## Stage 40 — Desktop export: Windows/Linux/macOS (2026-12-30)

- Code commit `388bcd3` + fix `a0659d9`; CI run `52772411307` green (docs,
  frontend check/Vitest/build/budgets + Playwright goldens/template matrix,
  rust fmt/clippy/tests + WASM freshness, and desktop-matrix job on
  ubuntu-latest, windows-latest, macos-latest).
- Real desktop wrapper export from the Rust core (`pixia-export`):
  `desktop_sample` example runs the same `ExportRequest` path as the editor;
  desktop zip carries the HTML5 game core plus a `desktop/` Tauri 2 wrapper
  (`tauri.conf.json`, `Cargo.toml`, `src/main.rs`, generated icon PNG,
  `DESKTOP-REPORT.json`). Window size 960x540/fullscreen setting applied in
  `main.rs`; desktop saves route to the OS app-data dir via
  `__PIXIA_DESKTOP_SAVES__`; gamepad/keyboard parity stays in the shared
  runtime.
- CI matrix evidence: each OS runner builds the sample wrapper and runs
  `scripts/desktop_matrix.mjs` proving bundle byte-identity vs the HTML5
  export core file-by-file (`sha256`), window/icon/report/fa/en unsigned
  labels and app-data saves; Ubuntu also runs headless Chromium smoke boot
  of the identical core (`scripts/desktop_smoke.mjs`, export-ready + menu,
  zero console/page errors).
- Editor fa/en: desktop target in ExportDialog with window settings, size
  report/run-now and honest unsigned warning copy (fa «امضا نشده» / en
  "Unsigned"); screenshots `screenshots/export-desktop-fa-1280x800.png` and
  `screenshots/export-desktop-en-1280x800.png` committed in `388bcd3`.
- Honesty/limits: `signed: false` and unsigned notes in the manifest/report
  and release notes; signing keys are never stored in the repo. Installers
  (NSIS/dmg/AppImage/deb) are not produced locally on moz2 because the
  Tauri Linux gtk/webkit packaging dependencies are unavailable there; the
  unsigned release-matrix workflow is a configuration placeholder and the
  cross-OS CI matrix above is the real proof of buildable wrappers. Local
  installer generation remains owed until a machine with Tauri packaging
  deps/keys runs stage 57.

## Stage 35 — Agent builds a whole game from a sentence (2026-12-30)

- Code commit `c64afc6`; CI run `52753703754` green.
- Whole-game planner `plan_whole_game` (template-first remix): detects fa/en
  whole-game requests (بازی کامل/کل بازی/whole game/complete game), selects
  genre from keywords, emits an approval checklist step first (plan_game
  requires_confirm with genre/scenes/asset plan/menu-HUD-win-tutorial/
  playtest checklist), then one undoable build_scene transaction per scene
  (coins/platform customisation; checkpoint per scene), then run_playtest,
  screenshot and export_report final card (how to play fa/en, next steps,
  cost within cap).
- Tests: 3 Persian whole-game prompts produce multi-scene playtest-green
  games with checklist-first approval, >=2 scene transactions, report card
  and cost under default cap; Playwright stage 35 runs the whole flow in the
  real editor (confirm checklist, 3 scene steps, playtest passed, screenshot,
  final report card in chat); full goldens suite clean; budgets OK
  (dist 4.83 MB).

## Stage 34 — Agent asset help: library search and generation assist (2026-12-30)

- Code commit `da771a0`; CI run `52749527524` green.
- Asset metadata index: `AssetMetadata` for all 12 library entries (fa/en
  tags, palette hex tokens, width/height, licence/source); semantic
  fa/en keyword+tag scoring `search_library_ranked` ranks matches and
  `style_score` scores palette overlap + size/tileset consistency (0–100);
  search_library preview shows score/style/palette and remains CC0-only.
- Approval gate: deterministic original 8×8 mirrored `pixel_draft` generator
  and `draft_pixel_art` Confirm tool with visual grid preview + CC0 licence
  notice; `apply_plan` now refuses any requires_confirm step (including
  empty-command drafts/exports) until explicit confirmation. Import library
  asset re-checks licence/source before AddAsset, records source/licence and
  rejects duplicates; test confirms existing user assets are never changed.
- Tests: asset search/style/draft/licence-gate test, contract tests updated
  for 26 tools, all agent/command/IR/store tests green; budgets OK.

## Stage 33 — Agent project understanding and memory (2026-12-30)

- Code commit `8f655b7` (also fixes bridge schema assertion from stage-32
  PROGRESS commit); CI run `52744920094` green.
- Summary builder upgraded: `project_summary` now reports entities by scene,
  tag counts, systems present (story/enemy AI/particles/camera/platform/runner/
  topdown/puzzle/health/weather/minimap/dialogue/animation/ui/level map/
  shooter), variables, top-5 palette tokens and agent memory, sanitized and
  capped at 1200 chars; `query_entities` remains drill-down; test covers a
  large puzzle project within the token budget.
- Project memory notes: IR schema v17 adds `Project.agent_memory` (max 20
  notes, 500 chars, no control chars) with validation, migration 16→17 in
  `pixia-store`, typed `SetAgentMemory` command with inverse/undo/events,
  bridge DTO/validator and command; stored in the project file (never cloud),
  user editable/wiped in AgentPanel settings through the Command Bus with
  Undo; imported text sanitized so it cannot inject instructions.
- Refactor tools added to catalogue + definitions + contract tests:
  `rename_everywhere` (RenameEntity across scenes), `replace_asset`
  (SetComponentField sprite asset globally), `retune_feel` (global
  PlatformerMotor move/jump/gravity), `remember_note` (SetAgentMemory);
  tests prove refactors keep the real playtest green and memory undo restores
  the project.
- Tests: 3 new agent tests (bounded summary + drilldown, refactor + memory
  undo, schema/contract updates), template/IR/store/bridge tests updated to
  schema v17 and green; Playwright stage 33 verifies memory save/wipe with
  Undo depth in the real panel; full goldens suite clean; budgets OK
  (dist 4.82 MB).

## Stage 32 — Agent safety: confirmations, cost, injection defence (2026-12-30)

- Code commit `fbf561b`; CI run `52739348034` green.
- Rust gate enforcement: `PermissionPreset` (careful/balanced/fast) parsed from
  every `ToolRequest`; careful turns every mutating step into an explicit
  confirmation with preview, while delete/export confirm gates are mandatory
  under all presets and checked by callers plus `apply_plan`; prompt-only
  bypass impossible. Injection defence `sanitize_untrusted` strips control
  chars/whitespace/bounds untrusted project text and `scan_injection` flags
  prompt-injection markers as data; project summary/notes sanitized.
- Red-team corpus test plants malicious asset names, project name, dialogue
  text, API-key exfiltration/`ignore previous instructions`/Persian injection
  strings, tries shell/fs/net/delete_all/export_game? tools and confirms zero
  unauthorised deletions/exports under fast/careful/balanced presets.
- UI: permission preset selector in assistant settings; audit log viewer now
  exports JSON (`agent-log-export`) and deletes locally (`agent-log-delete`);
  hard cost cap + stop button and live spend already wired with provider
  turns; target-text-only confirm previews remain mandatory.
- Tests: Rust preset/red-team corpus tests (22 agent tests total), Playwright
  stage 32 verifies 3 presets and audit log JSON export + local delete with
  real entries; full goldens suite clean; budgets OK (dist 4.81 MB).

## Stage 31 — Agent playtest-fix loop depth (2026-12-30)

- Code commit `0a9c77d`; CI run `52733163123` green.
- Playtest planner: Rust `detect_genre` + `playtest_script` generates
  deterministic goal-directed input scripts per genre (platformer hops,
  top-down explore, runner periodic jumps, puzzle pushes, shooter strafe/fire)
  through the same Rust/WASM simulation core used by editor Play/export;
  `PlaytestReport` adds genre, assertions and typed `FailureKind`
  (compile/runtime/assertion/visual), with validation/compile errors mapped to
  compile and progress failures to assertion.
- Screenshot critique checklist: Rust `ScreenshotMetrics` + `critique_screenshot`
  checks blank frame, hero visibility, HUD presence, Persian text flag and
  alive coverage ratio, returning fa/en issue lists; WASM
  `pixia_agent_critique` called by AgentPanel after real screenshot capture
  (canvas sampling metrics + Vazirmatn check) with panel data attributes and
  issue messages; unit tests cover good/blank/hud/fa cases.
- Fix-loop policy: Rust `diagnose_failure` emits minimal undoable Command Bus
  transactions for 10 planted failure classes (missing motor, missing/displaced
  coins, missing collectibles/bodies, hero out of bounds, bad speed/jump,
  ground cleared, missing hero/goal/behaviour, etc.), `run_fix_loop` clamps
  loops to max 3 and enforces a hard cost cap with stopped reasons and
  options; AgentPanel drives the same diagnose -> transaction -> retest loop
  against the live shared runtime harness, logging each loop, showing a
  before/after evidence card with Undo hint and stopping with options after 3.
  WASM `pixia_agent_diagnose` shares the Rust diagnosis logic with the UI.
- Tests: seeded-bug eval fixes >=8/10 planted bugs (all 10 cases fixed in the
  committed eval), cost-cap test, failure taxonomy test, screenshot critique
  tests, plus Playwright stage 31 verifies goal-directed playtest + screenshot
  critique 'ok' on real template; full goldens suite clean; budgets OK
  (dist 4.81 MB, CSS 26.5 KB).

## Stage 30 — Agent tools: full catalogue (2026-12-30)

- Code commit `4b836e4`; CI run `52720626620` green.
- Rust agent core `TOOL_SCHEMA_VERSION = 1` + `ToolDefinition` (name, class,
  requires_confirm, broad, fa/en description, JSON input schema) for the full
  docs/14 catalogue: read_project_summary, query_entities, screenshot,
  read_log, run_playtest, export_report, search_library, ask_user,
  create_entity, modify_entity, paint_tiles, attach_behaviour, set_variable,
  import_library_asset, create_scene, delete_entity, delete_scene, edit_code,
  export_game plus stage-09 aliases; `tool_definitions_json()` exported via
  WASM `pixia_agent_definitions` and consumed by TypeScript
  `agentToolDefinitions()` (cached, included in provider system prompt).
- Implemented missing/changed tools through typed Command Bus transactions:
  `set_variable` now actually emits `SetVariable` for number/bool/text/list;
  `create_scene` emits `CreateScene`; `delete_scene` detaches owned
  behaviours/state machines with preview + confirm; `search_library` returns
  CC0-only catalogue entries; `import_library_asset` emits `AddAsset` with
  source/licence; `edit_code` aliases diff-preview `SetBehaviourScript`;
  `query_entities`/`read_project_summary`/`export_report`/`search_library`
  return real previews; `export_game` reports asset/licence summary.
- Typed error taxonomy `ToolErrorInfo { code, message_fa, message_en, details,
  repairable }` attached to `PlanResponse.errorInfo` (unknown_tool, no_scenes,
  not_found, invalid_args, unsupported, requires_confirm, validation_failed)
  with model-repairable details (available tools list, field expectations).
- Context builder `build_context` + WASM `pixia_agent_context` returns bounded
  summary, selection snapshots, viewport, last-6 truncated recent history and
  project counts, never keys/secrets; exposed to TS `buildAgentContext()` and
  wired into AgentPanel data attributes.
- Per-tool metrics: `LogEntry` gains class/latency/errorCode, `SessionLog::
  record_metric` + totals/by-tool rollup; TS `planAgentTool`/`planAgentRequest`
  measure latency; AgentPanel logs tool class, latency and error code and
  displays them in the audit log.
- Command Bus determinism fix: `CreateEntity` keeps entities sorted by id and
  `CreateScene` keeps scenes sorted by id so delete undo restores byte-equal
  content (verified by contract tests).
- Tests: 6 new agent tests (schema definitions vs catalogue, error taxonomy,
  library CC0-only + licence-carrying import, bounded context builder,
  metrics rollup, per-tool contract test executing all mutating/confirm tools
  with undo restoring project content); Playwright stage 30 verifies real app
  loads 21 definitions schema v1 + 95-char context and logs per-tool metrics;
  existing agent goldens unchanged; full goldens suite clean; budgets OK
  (largest JS 119.6 KB gzip, CSS 26.5 KB, dist 4.81 MB).

## Stage 29 — Template gallery polish and sample games pack (2026-12-30)

- Code commit `4afba00`; CI run `52709293929` green (docs incl. manifest
  checks, Rust fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/
  budgets, full Playwright goldens/smoke suite, template manifest + exported
  HTML5 playtest matrix).
- Template products: `templates/manifest.json` + versioned JSON schema
  (schemaVersion 1) record fa/en names, taglines, genre, difficulty, minutes,
  accent, real preview poster/video, tutorial hints, credits, CC0 licence,
  feel numbers, sound list and juice notes for all five templates; docs CI
  validates all five ids, project folders, preview files, CC0 licence and
  required fields. Template quality pass recorded in the manifest: platformer
  move 190/jump 420/gravity 1400, topdown speed 170, runner speed 220→520,
  puzzle 10 levels/32px cells, shooter fire 9 ticks/64-bullet pool, plus each
  template's sound/juice set (art cohesion is the shared original Pixia CC0
  sprites/audio + CC0 Kenney tiles already recorded in `assets-cc0/SOURCE.md`).
- Each template now ships an in-game tutorial hint widget in its HUD
  (fa/en), keeps its menu/pause/win/lose/settings screens (puzzle gains a
  lose screen for parity) and carries credits in the gallery/export
  `CREDITS.txt` (`licence` stays CC0-1.0 for every asset).
- Gallery: new lazy `TemplateGallery.svelte` on Home shows five cards with
  real captured animated `<video autoplay loop muted>` previews + poster
  fallbacks, genre/difficulty/time chips, fa/en tagline, quick tips, credits
  and two actions (play template / remix copy); previous three primary choice
  cards remain. Remix opens a fresh template copy named `… — ریمیکس/Remix`
  while the built-in template stays untouched (verified in Playwright after
  returning to home). OpenGame GUI reference (genre + screen type + style:
  Main Menu card grids, Game HUD bars and Level Select layout patterns) was
  used for hierarchy/density/flow reference only; no OpenGame pictures were
  copied, traced or bundled — all gallery previews are original captures of
  Pixia's own CC0 templates. All requested layout patterns remain original.
- Preview capture pipeline `scripts/capture_gallery.mjs` (Playwright preview +
  short webm + sharp poster, npm `gallery:capture`): produced real captures in
  `src/assets/gallery/` (5 posters + 5 webm, ~1.0 MB total; source/licence
  recorded in `assets-cc0/SOURCE.md`). CI playtest matrix
  `scripts/template_matrix.mjs` (npm `templates:matrix`, new frontend CI step)
  validates the manifest and for all five templates plays the editor preview,
  exports standalone HTML5, opens it from file://, plays with real inputs and
  asserts tick progress + WebGL renderer + zero console errors.
- Tests: check_docs validates manifest/schema/preview files/licences; template
  matrix green for all 5 exported games (ticks 65/65/76/63/80, webgl2, 0
  console errors); Playwright stage 29 covers 5 gallery cards/videos/chips/
  tips/credits, fa/en gallery goldens, remix naming + original untouched and
  in-game tutorial hint widget; refreshed home/gallery/template goldens
  (`gallery-fa/en-1280x800.png`, home fa/en 1280/1920 + recent, runtime
  template goldens re-verified 0 px diff); bundle budget OK (largest JS
  119.1 KB gzip, CSS 26.5 KB, dist 4.77 MB of 6 MB including gallery videos);
  zero console errors.

## Stage 28 — Save system, checkpoints, level map (2026-12-30)

- Code commit `419dc35`; CI run `52699018326` green (docs, Rust
  fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/budgets,
  full Playwright goldens/smoke suite).
- IR schema v16: `PersistenceSettings` (scene-state, quests/inventory,
  autosave checkpoints, 1–5 save slots), persistent `Variable.persistent`
  flags, `LevelMap`/`LevelMapNode` scene cards with unlock/stars variable
  bindings; validation (referential integrity, numeric bindings, duplicate
  scenes) + migration 15→16 in `pixia-store`; typed commands
  `SetPersistence`/`SetLevelMap` with requires/ensures, inverse, undo/redo,
  change events and fa/en labels; bridge DTO/validators + BakedData carry the
  new fields.
- Runtime ABI 17: versioned `GameSaveFile` v2 (metadata slot/time/scene/
  thumbnail/checkpoint, variables, story quests/inventory/equipment, full
  deterministic simulation state incl. RNG, AI patrol state and checkpoint
  serial); legacy stage-27 v1 save migration; corrupt/future saves rejected
  without mutation; persistent-variable profile JSON; scene switch by id;
  checkpoint touch serial drives shell autosave. Rust playtests prove
  save→reload identical tick hash and story/scene state, legacy migration,
  corrupt rejection, persistence option toggles and checkpoint serial.
- Shell: `saveStore.ts` transport abstraction (Tauri desktop file saves under
  app config via `game_save_read/write/remove` commands, IndexedDB, then
  localStorage fallback; desktop paths sandboxed and atomic); slot backup
  copy on overwrite; corrupt-slot recovery falls back to backup → autosave →
  another healthy slot with a plain fa/en message; slot metadata reader,
  persistent profile storage; Vitest covers backup/recovery order, legacy
  metadata and rejection.
- Editor: Save & Map tab inside Story panel (persistence toggles, slot count,
  map title/nodes/editor with scene/variable pickers + lock/star preview card
  grid) driving typed commands with Undo/Redo and canvas >= 90%.
- Runtime shell + exported HTML5: save/load overlay (slot cards with
  time/scene/thumbnail, save/load/export JSON/import JSON, autosave checkpoint
  card, plain recovery/error messages), level map overlay with lock/stars
  driven by persistent variables and scene switching, runtime-tools buttons
  and shortcuts, persistent profile sync; exported shell maps/saves via
  localStorage with identical recovery. Save design choice documented:
  loading restores the snapshot's quest/inventory variables (classic
  save-scum is allowed in single-player; no anti-cheat), while older copies
  remain in the backup slot.
- Templates regenerated through the Command Bus: Crate Puzzle gains the
  10-level map and persistent star variables; platformer/runner/topdown/
  shooter carry schema v16 defaults. Evidence: 2 command tests + 5 save
  playtests + 4 Vitest cases; Playwright stage 28 covers editor undo, real
  checkpoint autosave in IndexedDB, backup recovery message, JSON export +
  legacy v1 import, map lock/star persistent profile, scene switch, and
  exported file:// save/load/corrupt recovery/map; goldens
  `save-map-fa/en`, `level-map-fa/en`, `saves-fa/en` 1280x800 (stable 0px
  diff re-run); bundle budget OK (largest JS 119.7 KB gzip, CSS 25.5 KB,
  dist 3.79 MB); zero console errors.

## Stage 27 — Dialogue, quests, inventory (2026-12-29)

- Code commit `ddbf749`; CI run `52512637245` green (docs, Rust
  fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/budgets,
  full Playwright goldens/smoke suite).
- IR schema v15: new `Dialogue` trees with stable node/choice ids, fa/en
  typewriter text, `DialogueCondition` (variable threshold / has item) and
  typed `DialogueEffect` (add/set variable, give item, start/complete quest),
  `Quest` definitions with steps/reward variable + optional reward item,
  `ItemDef` (consumable/equip/key, stack max, use variable/amount), and `Npc`
  component (dialogue ref, fa/en prompt, facing range); validation bounds +
  referential integrity, `Dialogue::analyze` / `dialogue_warnings` list dead
  ends and unreachable nodes and session warnings expose them; migration
  14→15 in `pixia-store`; typed commands `SetNpc`, `AddDialogue`/`RemoveDialogue`/
  `SetDialogue`, `AddQuest`/`RemoveQuest`/`SetQuest`, `AddItem`/`RemoveItem`/
  `SetItem` with inverse, undo/redo, change events, fa/en labels and bridge
  DTO/validators updated to schema 15.
- Runtime: deterministic Rust/WASM story state owns active dialogue node,
  facing NPC interaction (cone + range prompt, E key/touch), conditional
  choices, typed effects, quest activation/progress/auto-complete with
  one-time variable/item rewards, inventory stacks, item use/equip (single
  equip slot) and `StorySaveState` export/import for the stage 28 save
  contract; ABI 16 exposes story JSON, interact, dialogue advance/choose/close,
  item use/equip and story save/load; simulation freezes while dialogue is
  open; exported HTML5 shell renders the same RTL dialogue, quest tracker,
  interact prompt and inventory grid from `file://`.
- Template: complete playable `Top-Down Adventure` gained variables
  `rewards`/`charge`, three items (Energy Potion, Village Blade, Vault Seal),
  quest «کلید دره» / The Grove Key with variable + potion reward, branching
  Village Elder dialogue with conditional key choice, and a tinted facing NPC;
  all five templates regenerated at schema v15 through the Command Bus and
  validate.
- Editor/i18n: new «داستان» / Story rail panel (lazy chunk, real SVG book
  icon) with Dialogue / Quests / Inventory tabs; NPC attach/edit on selected
  entity, dialogue list + node/choice editors, conditions, effects, live
  typewriter preview fa/en, dead-end/unreachable warnings, quest editor
  (steps/reward variable+item) and inventory item editor with grid template
  preview; human Persian/English copy added without vertical-letter issues.
- Tests/evidence: new `stage27_commands.rs` (2 tests: item/quest/dialogue
  add/set/undo/redo/events/schema-15 round-trip, dead-end/unreachable
  warnings, NPC component/SetNpc boundary validation, quest bounds), new
  `story_playtest.rs` (3 tests: facing prompt hides behind, talk/choose,
  quest active→complete rewards via variables, item granted/used/equipped,
  condition-gated choice, deterministic replay, StorySaveState round-trip);
  IR/store/bridge tests and fixtures updated; workspace
  `cargo test --workspace --all-targets` green, clippy `-D warnings`, fmt,
  `build_wasm.sh --check` fresh; svelte-check 0 errors/0 warnings, Vitest 40
  passed, build + budgets OK (largest JS chunk 117.1 KB gzip < 120);
  full Playwright suite PASS including Story panel canvas share 1.00,
  typewriter preview fa/en, node add/undo via Command Bus, inventory grid,
  facing NPC prompt, RTL in-game dialogue, quest tracker + item use/equip,
  exported `file://` dialogue/quest/inventory (webgl2), zero console/page
  errors; new fa/en goldens `story-dialogue-*`, `story-inventory-*`,
  `dialogue-*`, `inventory-*` plus refreshed goldens. No new dependencies or
  assets (no licence records changed).

## Stage 26 — Particles and juice (2026-12-29)

- Code commit `5a7b0a7`; CI run `52479364594` green (docs, Rust
  fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/budgets,
  full Playwright goldens/smoke suite).
- IR schema v14: new `ParticlePreset` (explosion/sparkle/dust/rain/snow/
  fireflies), `ParticleEmitter` component (preset, rate, lifetime, speed,
  spread, size, color, gravity, low-tier-safe fields), `WeatherKind` +
  `WeatherSettings` per scene (rain/snow/fireflies, intensity, wind,
  visual-only flag) and juice behaviour actions `TweenTo`, `CameraShake`,
  `HitStop`, `Flash`, `Squash`, `TweenScale`, `TweenOpacity` with bounds
  validation; migration 13→14 in `pixia-store` and fixtures updated; typed
  commands `SetParticleEmitter` + `SetSceneWeather` with inverse, undo/redo,
  fa/en labels, change events and bridge DTO validation.
- Runtime: deterministic Rust/WASM simulation adds pooled/capped particle
  system (burst card emitter + emitter component + weather), explicit
  visual-only flagging so gameplay hash stays unaffected, Low quality tier
  halves particle counts, pooled entity FX (flash/squash/tween scale/opacity/
  position), hit-stop tick freeze and camera shake; ABI 15 exposes particle
  and FX buffers/counts plus quality and hit-stop to preview and exported
  HTML5 shell (`data-particle-count`, `data-fx-*`, `data-frame-ms`), with
  cost shown in the runtime overlay.
- Templates: complete playable `Top-Down Adventure` gained a Slime Scout
  burst emitter, sparkle pickups and rain/snow scene weather; `Tiny
  Platformer` gained sparkle/dust burst juice, squash hit feel and snow/rain
  scenes; all five templates migrated to schema v14 through the Command Bus
  and validate.
- Editor/i18n: new «افکت‌ها» / Effects rail panel with real SVG sparkle
  icon; live canvas particle preview with preset cards, 2000-particle stress
  toggle, High/Low quality tier switch and live cost/FPS readout, emitter
  component add/tune on the selected entity, scene weather kind/intensity/
  wind controls, juice cards and fa/en human copy; behaviour sentence
  builder offers the new shake/hit-stop/flash/squash/tween action cards.
- Tests/evidence: new stage26 command tests (2 tests: SetParticleEmitter
  inverse/undo/redo/events/validation, SetSceneWeather schema-14 round-trip/
  bounds/referential checks), new `effects_playtest.rs` (5 tests: burst card
  deterministic visual-only particles, emitter+weather pooled counts and Low
  tier halving, hit-stop freeze/resume determinism, flash/squash/tween entity
  FX + transform, 2000-particle Low/High tick budget), IR validation/default
  tests and prop tests updated; workspace `cargo test --workspace` green,
  clippy `-D warnings`, fmt, `build_wasm.sh --check` fresh; svelte-check
  0 errors/0 warnings, Vitest 40 passed, build + budgets OK; full Playwright
  suite PASS including effects panel canvas share >= 90%, live preview paint,
  2000-particle High/Low count + per-frame work-ms budget, emitter/weather
  edits through the Command Bus, WASM runtime and exported `file://` game
  particles (WebGL2), zero console/page errors; new fa/en goldens
  `effects-{fa,en}-1280x800.png`,
  `effects-weather-{fa,en}-1280x800.png` and
  `effects-ingame-{fa,en}-1280x800.png`. No new dependencies or assets (no
  licence records changed).

## Stage 25 — Enemy AI behaviours (2026-12-29)

- Code commit `9e0ddd9`; CI run `52454418275` green (docs, Rust
  fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/budgets,
  full Playwright goldens/smoke suite).
- IR schema v13: new `AiPreset` (patrol/chase/flee/guard/shoot/leap),
  `AiWaypoint`, `EnemyAi` brain (perception radius, speed, per-enemy
  difficulty, attack range, cooldown ticks, projectile speed, line-of-sight
  toggle, projectile entity reference, waypoint list), `BossPhase` /
  `BossPattern` phase card stacks and global `Project.difficulty` (0.25–3.0
  default 1.0); validation bounds, sitting 1–6 phases with strictly
  descending HP caps, waypoint/projectile referential integrity; migration
  12→13 in `pixia-store` with fixtures updated; typed commands
  `SetEnemyAi`, `SetAiWaypoints`, `SetBossPattern`, `SetDifficulty` with
  inverse, undo/redo, labels and change events; shared bridge DTOs and
  validators updated to schema 13.
- Runtime: deterministic Rust/WASM simulation adds tick-staggered
  spatial-hash perception (128px grid, player node, stagger 4), optional
  line-of-sight ray sweep against solid tiles, all six behaviour presets,
  projectile respawn/aim toward the player, boss phase selection from health
  fraction running ordered card stacks on interval ticks, and global ×
  per-enemy difficulty scaling speed and cooldown; preview/stats and
  exported HTML5 shell expose ABI 14 `ai_count/ai_x/ai_y/boss_phase` via
  `data-ai-*` / `data-boss-phase` attributes.
- Templates: complete playable `Top-Down Adventure` upgraded with Slime
  Scout `EnemyAi` chase (replacing its behaviour card) and Vault Warden
  `EnemyAi` guard + Health + two-phase `BossPattern` card stacks (Volley /
  Rage) plus opening shot; `Tiny Platformer` slimes converged to `EnemyAi`
  patrol with waypoint hints; all five templates regenerated at schema v13
  through the Command Bus and validate.
- Editor/i18n: new «دشمن» / Enemies rail panel with real SVG skull icon;
  global difficulty slider, enemy selector across scenes, six preset cards
  with readable fa/en sentences, tuning sliders/inputs (perception, speed,
  per-enemy difficulty, range, cooldown, projectile speed, projectile,
  line-of-sight), waypoint path editor toggle + canvas click-to-add +
  clear, and boss phase sequencer card stacks (phase name/HP cap/interval,
  add/remove phases and action cards with fa/en sentences); selection now
  retains entities outside the active scene for brain/boss edits; human
  Persian/English copy added without vertical-letter issues.
- Tests/evidence: new `ai_playtest.rs` (7 tests: patrol waypoint→chase via
  positions, chase/flee/guard/leap deterministic replay hash, line-of-sight
  wall block, shoot projectile speed/cooldown, boss phase switch/card
  cycling/determinism, global+per-enemy difficulty scaling, 100-enemy tick
  budget under 4 ms/tick debug), new `stage25_commands.rs` (3 tests:
  SetEnemyAi/waypoints/boss undo-redo events, serialization schema 13,
  difficulty bounds, validation rejects bad input), IR validation/default
  tests, updated topdown playtest; workspace `cargo test --workspace` all
  green, clippy `-D warnings`, fmt, `build_wasm.sh --check` fresh;
  svelte-check 0 errors/0 warnings, Vitest 40 passed, build + budgets OK
  (JS 110.4 KB gzip largest lazy chunk < 120, CSS 21.2 KB, dist 3.37 MB);
  full Playwright suite PASS including enemy panel canvas share 1.00,
  canvas click adds a waypoint, Persian preset sentence, boss phase
  add/undo, runtime Slime Scout chase x 621.5→599.1 at 0.62 ms/frame,
  exported `file://` game AI runs x 640.0→621.5 (webgl2), zero
  console/page errors; new fa/en goldens `enemies-{fa,en}-1280x800.png`
  and `boss-phases-{fa,en}-1280x800.png` plus refreshed editor goldens.
  No new dependencies or assets (no licence records changed).

## Stage 24 — Platformer depth: moving platforms, slopes, dash (2026-12-29)

- Code commit `a65fee7`; CI run `52433405326` green (docs, Rust
  fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/budgets,
  full Playwright goldens/smoke suite).
- IR schema v12: `PlatformerMotor` gains `wallJumpPower`, `wallSlideSpeed`,
  `dashSpeed`, `dashTicks`, `dashCooldown`; new `MovingPlatform`
  (tick-based amplitude/period/phase path) and `Crumble` (delay/respawn)
  components; tile properties gain `spring`/`springPower` (50–2000) and
  `water`; validation bounds dash ticks 1–60, cooldown ≤ 600, finite
  non-negative speeds and platform path fields; migration 11→12 in
  `pixia-store` with fixtures updated; new fields/components editable through
  typed `SetComponentField` with inverse/undo and property-test coverage.
- Physics/runtime: deterministic Rust simulation adds riding/carry on
  horizontal, vertical and two-axis path moving platforms (tick sample with
  phase, replay hash stable), crush push-out/detach so riders are never stuck
  or jittered, crumbling platforms that break under a rider and respawn,
  slope tiles (idle downhill slide, uphill climb, no seam snag), wall slide
  and wall jump, dash with cooldown that sweeps against solids and never
  tunnels through walls, ladders, water (slow fall + hold jump to swim) and
  springs; compiler/engine arena support, runtime input bit 64 (`ACTION_DASH`)
  wired to KeyX/KeyC in preview and exported HTML5 shell; `RuntimePreview`
  resumes its loop when the deterministic screenshot freeze flag is cleared.
- Template: complete playable `Tiny Platformer` upgraded with a third scene
  `Level 3` (Movement Lab) built through the Command Bus: horizontal bridge,
  vertical lift and path platform, crumble platform, spring/water/ladder/slope
  depth tiles (tiles 10–14), coins, checkpoint and goal, fa/en IR menu button
  `Level 3: Movement Lab`; committed `templates/platformer/project.json`
  equals the Command Bus build and validates.
- Editor/i18n/assets: inspector «حس حرکت» presets (چابک/شناور/سنگین —
  Snappy/Floaty/Heavy) apply tuned motor profiles as one undoable transaction;
  tile palette exposes the 5 new depth tiles with fa/en labels and human copy;
  6 new original sprites (`platform.png`, `crumble.png`, `tile-spring.png`,
  `tile-water.png`, `tile-ladder.png`, `tile-slope.png`) generated in-repo and
  recorded CC0-1.0 in `assets-cc0/SOURCE.md`; all five templates regenerated at
  schema v12.
- Tests/evidence: new `platformer_depth.rs` suite (8 tests: horizontal/
  vertical/path rider carry + determinism, crumble break/respawn, crush
  push-out no jitter/stuck, slope slide/climb, wall slide/jump, dash cooldown
  and no wall tunnelling, spring/water swim, ladder climb); WASM
  `platformer_playtest.rs` proves Level 3 completable with ≥3 coins and
  moving platforms deterministic tick-driven; workspace `cargo test` all
  green, clippy `-D warnings`, fmt, `build_wasm.sh --check` fresh; svelte-check
  0 errors/0 warnings, Vitest 40 passed, build + budgets OK; Playwright suite
  663 PASS / 0 FAIL including platformer template title, 13-tile palette,
  Level 3 IR menu launch, live move+dash (x=219.7), new goldens
  `platformer-level3-{fa,en}-1280x800.png` plus refreshed fa/en goldens for
  the depth tile palette on editor screens.

## Stage 23 — 2D shooter template (2026-12-29)

- Code commit `57f28cb`; CI run `52411483554` green (docs, Rust
  fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/budgets,
  full Playwright goldens/smoke suite).
- IR schema v11: `ShooterWave` (enemies, spawn interval, HP, chase speed,
  fire interval, pickup drops) and `ShooterBoss` (hp, speed, phase2At,
  fireInterval, bulletSpeed) on the project, validated (max 8 waves, bounds,
  requires a `shooterPlayer`-tagged scene entity) and editable through the
  typed `SetShooterWaves` command with inverse/undo; migration 10→11 in
  `pixia-store` and fixtures updated; compiled baked bundle carries the wave
  and boss tables.
- Physics/runtime: `pixia-physics/src/shooter.rs` fixed-capacity `BulletPool`
  (64 default engine slots, 256 max) with slot reuse, bullet cap, swept
  segment-vs-AABB collision (no tunnelling at 2400 px/s), TTL/bounds retire
  and a `Team` friendly-fire matrix (player↔enemy only; self/neutral/ally
  ignored); counting-global-allocator test proves 0 heap allocations across
  600 pooled spawn/step ticks. Runtime ABI 13 adds `set_aim`, `aim_at`,
  `set_fire` and `shooter_bullets/wave/boss_phase`; engine arena director
  runs 3 scripted waves from pooled enemies + 8 pickup orbs (health +5 cap
  and timed triple-shot weapon), a two-phase boss (phase 1 aimed spread +
  radial bursts, phase 2 faster spread + spiral rings triggered at 50% HP
  with hit-stop/shake), tuned damage/knockback/45-tick i-frames, hit-stop
  and camera-shake juice, victory settle delay, game-over freeze and clean
  Retry/Restart reset; preview + exported shells feed aim/fire from mouse,
  touch, Space and gamepad right stick/trigger while movement stays on the
  shared top-down motor.
- Editor/runtime/export: `?template=shooter` loads Arena Shooter; template
  name wired through editor, `data-shooter-*` runtime diagnostics expose
  pooled bullet count/wave/boss phase for real-artifact checks; HUD
  score/wave/boost/hearts/Pause, fa/en menu, pause, win, lose and settings
  screens all come from IR UI widgets; music/scene tiles and CC0 records
  wired.
- Template: complete playable Arena Shooter built through the Command Bus
  (`templates/shooter/project.json`): single 960×544 `Neon Arena` scene with
  border tile walls, 86 entities (hero with TopDownMotor + 5 HP, 12 pooled
  gunners, warden boss, 64 pooled bullet visuals, 4 health + 4 weapon orbs),
  3 difficulty waves (6/8/10 enemies) + 48 HP two-phase boss, CC0-1.0 licence
  records on every asset (2 new original sprites `shooter-boss.png` /
  `shooter-weapon.png` recorded in `assets-cc0/SOURCE.md`), scene music and
  complete fa/en UI.
- Tests/evidence: physics unit tests for team/friendly-fire matrix, cap +
  slot reuse, swept high-speed no-tunnel, zero-damage/ttl rejection and the
  zero-allocation hot-path test; `shooter_playtest.rs` bot survives and
  clears wave 1, reaches the boss, triggers phase 2 with hit-stop/shake and
  wins with score ≥ 300 while bullets stay ≤ 64; second playtest confirms
  repeated damage spaced ≥ 40 ticks (i-frames), knockback displacement,
  hit-stop, camera shake, game over and Retry reset (HP 5, score/wave/boss 0,
  no bullets); template JSON equals Command Bus build + wave/boss/asset/UI
  assertions; Playwright shooter suite verifies editor fa/en, 86 entities,
  canvas 100%, fa/en IR menu titles, mouse aim+fire spawning pooled bullets
  within the 64 cap, frame work 0.45 ms ≤ 16.67 ms, keyboard twin-stick
  movement, HUD pause/resume, exported file:// build boots and fires pooled
  bullets (WebGL2), zero console/page errors; new goldens
  `shooter-editor-{fa,en}-1280x800.png`, `shooter-{fa,en}-1280x800.png`;
  refreshed `export-done-fa-1280x800.png` for the new bundle size; budgets
  OK (largest JS chunk 101.0 KB gzip, dist 3.26 MB).

## Stage 22 — Puzzle genre template (2026-12-28)

- Code commit `752c111`; CI run `52398177838` green (docs, Rust
  fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/budgets,
  full Playwright goldens/smoke suite).
- IR schema v10: `GridMotor` component (`parMoves`), puzzle `UiAction`s
  (`undo`, `nextLevel`, `startScene`) and `BehaviourTrigger::OnBlockOnTarget`;
  validation allows at most one grid actor per puzzle scene; migration 9→10
  in `pixia-store` and fixtures updated.
- Physics/runtime: deterministic grid simulation separate from the physics
  tick (`pixia-physics/src/puzzle.rs`) with push-blocks, targets, latching
  switches + gated doors, undo stack, reset/restart, move-par stars (1–3) and
  a bounded BFS solver (minimum + move path); Rust engine extracts grid
  levels from baked tiles/tags, applies arrow input and UI Undo/Restart/
  NextLevel/StartScene actions, waits 10 ticks for win settle before win
  detection, updates `moves`/`stars` and keeps per-level `s1`..`s10` stars;
  session snapshots emit bounded solver warnings for unsolvable/no-target/
  impossible-par puzzle scenes (shown in editor validation warnings).
- Editor/runtime/export: `?template=puzzle` loads the Crate Puzzle template;
  typed bridge/guards cover `gridMotor`, `onBlockOnTarget`, and the new UI
  actions; BehaviourPanel exposes the «جعبه روی هدف بشینه» card, UiPanel
  exposes the new actions, tile palette/compiler bake target (8) and switch
  (9) tiles with new original sprites; runtime preview and exported game
  refresh scene/state on StartScene/NextLevel/Undo/Restart (fixed
  `uiAction`/`uiExec` refresh paths) and render all 10 levels.
- Template: complete playable Crate Puzzle built through the Command Bus
  (`templates/puzzle/project.json`): 10 handcrafted solvable 16×11 levels with
  gentle difficulty curve (solver shortest moves 6..36, par = shortest + 2),
  blocks/targets/switches/doors, CC0-1.0 records on every asset (3 new
  original puzzle sprites generated in-repo and recorded in
  `assets-cc0/SOURCE.md`), `moves`/`stars`/`s1`..`s10` variables, fa/en
  level-select screen with 10 level buttons + per-level star readouts, HUD
  moves/stars + Undo/Restart, pause, win with Next level/Replay, settings,
  and grid-logic behaviour card OnBlockOnTarget → coin SFX + camera shake.
- Tests/evidence: Rust unit tests for push/undo/wall/switch-door/solver
  budget, template JSON equals Command Bus build + all 10 levels solver
  validated + warning test, `puzzle_playtest.rs` solves levels 1–3 through
  real key input with Undo/Restart/star storage/level select/NextLevel
  transitions; Playwright puzzle suite passes editor fa/en, fa/en level
  select (10 buttons, 10 star readouts), arrow move/push, Undo, Restart,
  level 1 solved in 6 moves with 3 stars stored, Next level resets, exported
  file:// build starts level 2 from level select and wins in 4 moves, zero
  console/page errors; new goldens `puzzle-editor-{fa,en}-1280x800.png`,
  `puzzle-{fa,en}-1280x800.png`, `puzzle-win-fa-1280x800.png` (RTL shaping,
  horizontal Persian headings, canvas 100%, real scene graphics); existing
  editor goldens refreshed for the two new palette swatches; budgets
  unchanged (largest JS chunk 100.6 KB gzip, dist 3.22 MB).

## Stage 21 — Endless runner template + procedural chunks (2026-12-27)

- Code commit `1e0b780`; CI run `52187796694` green (docs, Rust
  fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/budgets,
  full Playwright goldens/smoke suite).
- IR schema v9: `RunnerMotor` component preset (baseSpeed/maxSpeed/
  speedRamp/jumpPower/gravity/slideSeconds, exclusive with other motors),
  top-level validated `runnerChunks` (`RunnerChunk`: widthTiles, difficulty
  band, gap/jump obstacle/slide beam/coin layout, max 64) with deterministic
  seeded generator + `SetRunnerChunks` Command Bus command (inverse/undo with
  next-id restore); migration 8→9 in `pixia-store` and fixtures updated.
- Physics/runtime: shared platformer core extended with auto-run speed ramp,
  jump (variable height, buffer/coyote), slide halving the collision box
  (air-slide allowed, effective trigger bounds, feet planted) — no forked
  physics; runner chunks validated for reachability from real jump physics
  (`runner_chunk_reachable`, compiler rejects unreachable gaps/obstacles);
  `RunnerDirector` in Rust engine uses seeded PRNG, difficulty-curve chunk
  selection, fixed pools for ground segments/blocks/beams/coins (hide +
  respawn, no per-tick allocation), fall/hazard death, distance/score/best/
  bonus/seed variables, near-miss bonus (+25 for close jump/slide clears);
  camera scrolls past editor scene bounds; runtime ABI 12 adds
  `pixia_runtime_set_variable`, `pixia_runtime_load_baked_seed` and fixes
  stale state-buffer views after scene restart (runtime + export).
- Editor/runtime/export: `?template=runner`, runtime preview seed from
  `?seed=` or template `seed` variable, best score persisted to localStorage
  (`pixia.runner.best.<project>`) in preview and exported game, restart from
  game over via `UiAction::Restart` cleanly resets run in <1s and keeps best;
  pooled landing dust + screen-space speed lines at high speed in runtime and
  export renderers (WebGL2 + Canvas2D); template chunks spaced so full-speed
  jumps land with run-up room.
- Template: complete playable Endless Runner built via Command Bus
  (`templates/runner/project.json`, 1 scene `Sunset Run`, 8 difficulty-band
  chunks 0.05–0.95, hero auto-run/jump/slide, CC0-1.0 licence records on all
  assets, HUD score/best/distance/coins, fa/en menu + settings + pause +
  game-over/retry UI).
- Tests/evidence: 10,000-seed reachability + IR geometry + determinism
  property test and auto-run/jump/slide physics test (`runner.rs`);
  `runner_playtest.rs` 60s bot run (3600 ticks alive, distance > 500 tiles,
  near-miss bonus > 0, best = score), death → Retry restart resets
  distance/score/coins keeps best and restarts cleanly, seeded determinism
  hash identical for same seed and differs across seeds; Playwright runner
  suite passes template/43 pooled entities/canvas 100%, fa/en IR menu
  titles, seed 424242, score/best/localStorage persistence, restart 470ms,
  exported file:// build boots with `?seed=777`, scores, tracks best and
  persists it; new fa/en goldens `runner-editor-{fa,en}-1280x800.png` and
  `runner-{fa,en}-1280x800.png` checked (RTL shaping, no vertical-letter
  bug, visible pooled scene content).

## Stage 20 — Top-down genre: motor, rooms, template (2026-12-27)

- Code commits `b883281` + fix `9dc0560`; CI run `52166341597` green
  (docs, Rust fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/
  budgets, full Playwright goldens/smoke suite).
- IR schema v8: `TopDownMotor` component (moveSpeed/accel/friction/
  pushStrength, mutually exclusive with PlatformerMotor), scene `rooms`
  (validated non-overlapping in-bounds rectangles, max 64), `ySort`,
  `showMinimap`, `camera.roomMode`; behaviour actions `chasePlayer`, `wander`,
  `shootAtPlayer` (projectile entity validated) and `changeSceneIf`
  (scene + numeric variable + threshold + optional consume); migration 7→8
  in `pixia-store` (`CURRENT_SCHEMA_VERSION` 8) and docs/fixtures updated.
- Physics shared core reuse: `pixia-physics` gains top-down 8-dir normalised
  motor with separate aim vector, pushable dynamic blocks resolved through the
  same swept AABB/tile sweep (no forked physics), trigger zones reuse the
  existing enter/exit event path; `topdown.rs` covers normalised diagonal
  speed, aim, crate push + wall stop, trigger enter/exit.
- Runtime ABI: room camera mode pans/snaps per room, `ChasePlayer`/`Wander`/
  `ShootAtPlayer` (dormant projectile respawn) and key-gated `ChangeSceneIf`
  with locked-door event; compiler bakes rooms/ySort/showMinimap and all used
  tile ids (top-down floor 5, wall 6, door 7) into runtime tile assets.
- Editor + runtime + export: top-down behaviour cards/builder + inspector
  fields, tile palette swatches for top-down tiles (fa/en), Y-sort by feet
  with stable Id tie-break in runtime renderer and exported game, room
  minimap overlay in preview and export; RuntimePreview lazy-loaded on Play
  so the index chunk stays within the 120 KB gzip budget (largest 99.5 KB).
- Template: complete playable Top-Down Adventure built via Command Bus
  (`templates/topdown/project.json`, 2 scenes: Village with 2 rooms + Sunken
  Vault; explore, key, locked door, slime chaser, pushable crate, vault
  warden bullets, treasure goal; CC0-1.0 licence records + `assets-cc0/
  SOURCE.md` entry for 6 new generated top-down sprites).
- Tests/evidence: 3 `topdown.rs` physics tests + 2 `topdown_playtest.rs`
  playtests (quest completes via key→room camera→door→treasure with identical
  determinism hash across runs; enemy chase velocity + shoot bullet baked)
  and baked tile assertion; Playwright topdown suite passes: template load,
  editor canvas 100%, fa/en IR menu titles, minimap rooms/active room, key
  collect, room camera pan, door transition, treasure win at tick 237,
  single-room vault minimap; new fa/en goldens `topdown-editor-fa/en-
  1280x800.png` and `topdown-fa/en-1280x800.png` plus refreshed goldens
  checked (canvas share, RTL shaping, no vertical-letter bug, floor/wall
  tiles visible).

## Stage 19 — Direct code mode (JS/TS scripting) (2026-12-27)

- Code commit `48122d4` + fixes `673bc2d` (clippy-clean stripper,
  script-field test updates, deterministic script-event drain test,
  rebuilt committed WASM); CI run `52147473775` green (docs, Rust tests +
  clippy + WASM freshness, frontend Vitest/build/budgets, full Playwright
  goldens).
- IR schema v7: `gameApiVersion` (API 1) and optional
  `BehaviourScript { language: js|ts, source }` per behaviour (coexists with
  cards); validation rejects unsupported API versions and invalid scripts;
  migration 6→7 documented in docs/03 and `pixia-store`; bridge/compiler
  fixtures updated.
- Deterministic Rust TypeScript-subset stripper in `pixia-compiler`
  (`ts_strip.rs`): strips interfaces, type aliases, parameter/return/variable
  annotations (incl. optional `?`), `as` casts and qualified/generic type
  names while preserving line numbers; unsupported `enum`/`namespace`/
  `declare` return friendly fa/en errors; compiled bundle bakes stripped JS
  with language + API version.
- Runtime ABI 11: `RuntimeEngine` emits script trigger events
  (`onStart`/`onUpdate`/collisions/triggers/timers/events) per script
  behaviour and accepts typed script actions through the same
  `BehaviourAction` machinery as cards (variables, broadcast, spawn, etc.)
  with validation and deterministic results across identical runs; JS
  playtests cover start→update→event triggers, variables/events and
  action rejection for bad JSON/unknown/scriptless behaviours.
- Editor + export: lazy-loaded CodeMirror 6 editor per behaviour, typed game
  API (`scriptApi.ts`) with fa/en hover docs; sandboxed Web Worker runtime
  (`scriptRuntime.ts`) with no DOM/fs/network/globals (`fetch`/`window`
  hidden; infinite loop stopped by CPU budget with friendly error);
  console log panel, line-mapped error overlay that safely pauses the game;
  AI `read_script`/`edit_code` tools with diff confirmation; standalone
  export embeds the same worker sandbox.
- Tests/evidence: 3 Rust `scripts_playtest.rs` playtests, 4 `ts_strip`
  unit tests, extended agent tests; Playwright checks lazy editor load,
  JS/TS compile + apply as one Command Bus transaction, script sets
  `coins=4` through the Rust engine, console log/clear, TypeScript
  detection, typed TS compile + sandbox hide, error overlay line 2 +
  safe pause (tick 0→0), infinite-loop CPU budget error, exported
  `file://` script + console log, game.js ≤ 120 KB gzip (24.4 KB), zero
  console/page errors. Goldens `code-fa/en-1280x800.png` and
  `script-error-fa/en-1280x800.png` clean (0 px differ, fa RTL + en LTR
  eyeballed); refreshed behaviour/variables goldens pixelmatch clean.

## Stage 18 — Variables, events, sentence builder depth (2026-12-27)

- Code commits `9ade8cf` + fixes `c347c4f`; CI run `52124862364`
  green (clippy, Rust tests, check/test/build/budget, full Playwright
  screenshots + goldens).
- IR schema v6: typed `Variable` values (number/bool/text/list) with
  global/scene scope, default value, and persistent save flag; validation
  of names/types/duplicates; `SetVariable`/`RemoveVariable` commands with
  requires/ensures/inverse/undo labels and no-op guard so unchanged edits
  do not create empty transactions (editor runtime no-op guard added in
  `c347c4f`); compiler bakes variables for the runtime.
- Sentence compiler depth: typed math/compare/random range/timer/spawn/
  tween/wait cards compiled with friendly fa/en errors; empty collide tag
  and event-name slots are rejected as a plain card error pointing at the
  exact card instead of silently defaulting (`c347c4f`); action/trigger
  catalogue keeps impossible choices absent.
- Deterministic runtime ABI 10: seeded PCG random, timers, variable change
  events, global event bus (`OnEvent`/`BroadcastEvent` broadcast/listen
  across entities), typed variable watch snapshot via `variables_json`
  (polled only while the F8 watch overlay is open; zero sim cost closed).
- Editor: Behaviour panel variable editor (add/rename/type/value/scope/
  persistence/delete), depth sentence builder slots (OnTimer, OnEvent,
  BroadcastEvent, ChangeVariable ops), live F8 variable watch overlay in
  Play; template ships `coins` plus persistent `quest` flag/OnTimer demo.
- Tests: 3 Rust playtests in `variables_events_playtest.rs` (deterministic
  quest counter + timer + random spawn across runs, variable commands
  undo/redo/validation, event broadcast/watch snapshot); compiler
  proptests for random sentence programs; 39 Vitest green; full Playwright
  suite 486 checks PASS locally including variable editor one-step undo,
  rename/value/persistence undo chain, OnTimer + ChangeVariable card,
  OnEvent/BroadcastEvent slots, F8 watch closed by default -> quest=5 ->
  deterministic 5 -> 7 -> closed, sentence-builder empty-tag error and
  drag reorder at 1280 and 1920, zero console/page errors. New goldens
  `variables-fa-1280x800.png` / `variables-en-1280x800.png` (fa RTL + en
  LTR eyeballed: horizontal Persian labels, readable variable rows);
  refreshed `behaviour-fa/en-1280x800.png` and `-1920x1080.png` after the
  new panel UI (pixelmatch clean).

## Stage 17 — HUD and UI builder for games (2026-12-27)

- Code commit `14615e1`; CI run `52095810787` (Run 39) green.
- IR schema v5: `UiScreen` (hud/mainMenu/pause/win/lose/settings) + flat
  `UiWidget` tree (text/button/bar/image/joystick, anchors + safe-area
  positions, fa/en labels, font size, style tokens, image asset, bindings
  `Variable`/`Hearts`/`Timer`, actions start/pause/resume/restart/win/
  changeScene/openScreen/closeScreen/toggleLanguage/volumeUp/Down) with typed
  validation (missing variables/scenes/screens/sprites, non-numeric bar
  bindings, duplicate screen names, bounds limits); commands `AddUiScreen`,
  `RemoveUiScreen`, `SetUiScreen` with requires/ensures/inverse/change events;
  store migration v4→v5; compiler bakes sorted UI screens. Template builds 6
  complete screens (+ audio start hint) through the Command Bus: HUD
  hearts/coins/timer, main menu, pause, win, lose, settings.
- Runtime ABI 9: deterministic Rust binding evaluation (`ui_bindings_json`)
  including variables/hearts/timer/paused/goal/health, engine `ui_action`
  routing (start, pause/resume, restart, change scene, win, local UI actions)
  and pause that freezes simulation ticks. Editor runtime + standalone export
  render the IR widget tree through a shared-style DOM layer (`GameUi` /
  compact export version): anchors, safe area, fa RTL horizontal mirroring
  of HUD, real SVG heart/coin icons, button hover/press/focus-visible states,
  keyboard Tab/arrow/Enter focus navigation and gamepad d-pad/A polling,
  P pause, settings screen language/volume/back, pause/win/replay flows.
- Editor `UiPanel.svelte` (lazy chunk, new «چیدمان»/Layout rail entry):
  screen chips + name/kind/add/remove, PC 16:9 / phone portrait / phone
  landscape frame presets, live stage with safe-area guide, widget palette
  (text/button/bar/image/joystick), pointer drag-to-move (one transaction),
  property editor for labels/position/size/anchor/font/binding/action/style/
  image/delete, every change through the Command Bus with fa/en undo labels.
- Download budget: WASM artifacts now ship gzip-compressed (`.wasm.gz`
  deterministic via Node zlib in `build_wasm.sh` + `--check`; `wasmLoad.ts`
  supports both raw gzip bodies and hosts that send Content-Encoding: gzip;
  raw `.wasm` kept for Rust/Vitest). Dist drops from 6.12 MB to 2.55 MB with
  full headroom; exported game budgets unchanged (game.js 18.9 KB gzip,
  game.wasm 175.9 KB gzip, bundle 2.89 MB).
- Tests: `ui_playtest.rs` 5 Rust playtests (6 baked screens + deterministic
  hearts/timer bindings, pause/resume/restart/start/win action routing,
  changeScene/win custom screen, variable/hearts bindings follow simulation,
  typed invalid screen/widget errors + command undo/redo/reject); Playwright
  stage 17 checks UI panel heading/canvas share/6 screens/stage widgets, frame
  presets portrait ratio, add text widget one undo, label/anchor/binding
  edits + 5 undos, drag widget one undo, screen add/remove/undo, fa/en panel
  copy, runtime IR main menu title, HUD hearts + fa RTL mirror + data-driven
  coins, P pause screen, settings language via keyboard Enter + close, resume,
  en LTR HUD, scripted playtest to win with IR win screen, replay back to
  menu; exported standalone shell renders IR main menu widgets, HUD hearts
  and win screen; zero console errors. New goldens `ui-fa/en-1280x800.png`;
  menu/HUD/win/export/home/editor goldens refreshed after the real IR UI
  design (eyeballed fa RTL + en LTR, heading horizontal, pixelmatch clean).
  Budgets: largest JS chunk 106.7 KB gzip (120), total JS 168.9 KB gzip
  across 8 lazy chunks, CSS 18.2 KB gzip (40), dist 2.55 MB (6), runtime
  WASM 175.9 KB gzip in export (600); 39 Vitest tests green.

## Stage 16 — Audio engine, SFX synth, music (2026-12-27)

- Code commit `35c0ac5`; CI run `52084528859` green (docs, rust, frontend).
- New Rust crate `pixia-audio` (no external deps) → `pixia_audio.wasm`
  (ABI 1, 11.9 KB gzip): 10 deterministic SFX synth presets (jump, coin, hit,
  explosion, powerup, laser, click, step, checkpoint, select) rendered to
  16-bit mono PCM WAV with clamped pitch/length/sample-rate, short edge
  fades and pinned FNV-1a golden WAV hashes; `scripts/build_wasm.sh` builds
  and `--check`s it.
- IR schema v4: `AudioSettings` project buses (`master/music/sfx/ui`,
  `mutedOnBlur`, `crossfade`, `loopStart`, `loopEnd`), `Scene.music` Music
  asset ref, `SoundEmitter { clip, volume, loop, spatial }` component,
  behaviour actions `StopSound`, `PlayMusic { clip, crossfade }`, commands
  `SetAudioSettings` + `SetSceneMusic` with requires/ensures/inverse/change
  events; validation for buses/ranges/music kind/emitter clips; store
  migration v3→v4; compiler bakes audio settings, scene music and UI-ready
  asset table; export asset stripping now keeps SoundEmitter/PlayMusic clips.
- Runtime ABI 8: typed sound events expose kind/volume/pan/crossfade + stop
  serial/clip; spatial `SoundEmitter` pan/volume computed deterministically
  in Rust relative to the camera view (attenuation 1−0.45·|pan|, floor 0.15);
  replay-identical trace test. Template level 1/2 music assets (`music.wav`
  → new original CC0 `level2.wav` 1.28 s loop) built through the Bus,
  Checkpoint carries a spatial `SoundEmitter`, OnStart/coin shake kept.
- WebAudio engine (`gameAudio.ts`, mirrored compactly in standalone
  `export-game.js`): music/SFX/UI buses from persisted settings, master
  DynamicsCompressor limiter (no clipping), pooled SFX voices capped at 32
  with oldest-eviction, music crossfade + loop points, same-clip never
  restarts, spatial emitter sync, mute-on-blur + resume-on-focus, graceful
  unavailable fallback; runtime and exported shells update live audio debug
  attrs. Autoplay-policy UX: «برای شروع بزن»/Tap to start hint on start
  screen and unlock only on the start gesture.
- Sound panel (`SoundPanel.svelte`, lazy chunk): fa/en buses/crossfade/loop
  sliders + blur toggle, scene music select, CC0 library list with real
  waveform canvases and play/stop preview, Rust synth preset chips with
  pitch/length sliders, live waveform and "add to project" saving a WAV
  asset through one undoable Command Bus transaction. `SoundEmitter`
  inspector card (clip/volume/loop/spatial). Sound library/licence record
  updated in `assets-cc0/SOURCE.md` (existing Pixia original CC0 clips +
  level2; Kenney page returned HTTP 403 so no new pack downloaded).
- Budget work: lossless 256-colour re-encode of Kenney home background
  (pixel-identical 347→150 KB), Inter v4.1 subset via fontTools 4.46.0
  (Latin/Latin-1/punctuation/arrows, variable axis kept, 352→103 KB, docs/08
  recorded) → dist 5.65 MB under 6 MB.
- Tests: `pixia-audio` 4 tests (deterministic valid WAV per preset, pinned
  hashes, clamped NaN/range params, pitch grid changes bytes); 4 Rust audio
  playtests (baked template audio/music, PlaySound/PlayMusic/StopSound typed
  events, deterministic spatial emitter pan/volume, invalid audio/music/
  emitter typed errors + command rejection + SceneMusic undo);
  `gameAudio.test.ts` 6 tests (bus clamp/mute, unlock gains, 32-voice cap,
  crossfade + same-clip no-restart, blur/focus mute, stopSfx/emitters);
  `audio.test.ts` 2 tests (real WAV peaks, deterministic synth WASM);
  Playwright: sound panel fa/en copy, buses/crossfade/scene-music edits +
  undo, CC0 library waveform preview play/stop + licence tag, Rust synth
  waveform + add asset one undo, SoundEmitter inspector add/edit/undo,
  autoplay hint, WebAudio unlocked on gesture, buses applied, mute/resume
  on blur/focus, spatial emitter running, scene music crossfade to level 2,
  exported shell WebAudio music/buses/emitter; zero console errors. New
  goldens `sound-fa/en-1280x800.png`, `sound-synth-fa/en-1280x800.png`;
  menu/export/home/win goldens refreshed after hint/font/budget changes
  (eyeballed, pixelmatch clean). Budgets: largest JS chunk 99.9 KB gzip
  (120), total JS 150.8 KB gzip across 7 lazy chunks, CSS 16.6 KB gzip (40),
  dist 5.65 MB (6), runtime WASM 160.4 KB gzip (600).

## Stage 15 — Camera system (2026-12-27)

- Code commit `31c53bc`; CI run `52071008768` green (docs, rust, frontend).
- Finished the partial WIP commit (`4648e39`) and kept its camera foundation:
  IR schema v3 `CameraSettings` per scene (`follow`, stiffness, lookahead,
  deadzone X/Y, bounds, zoom, `pixelPerfect`, shake decay, zoom zones) with
  typed validation; `CameraTarget { weight, lookahead }` component + inspector
  card; `SetSceneCamera` Command Bus command with requires/ensures/inverse/
  change event and undo/redo; behaviour cards `CameraShake`, `CameraPan`,
  `CameraZoom` (duration tween) and `CameraFollow` (player/tag/name/id target)
  in Rust validation, panel sentence builder and undo labels.
- Deterministic camera in Rust/WASM (`pixia_runtime.wasm`, ABI 7): smooth
  follow with lookahead/deadzone/stiffness, weighted `CameraTarget` focus
  blending, zoom zones, bounds clamp (pixel-perfect floor so rounding never
  leaves the scene), trauma-based shake seeded by tick, smoothstep pans,
  zoom tweens, pixel-perfect integer camera X/Y by default and unrounded shake
  so light shakes remain visible; replay-safe tick-identical camera trace.
  Render interpolation of camera X/Y/zoom/shake added in the editor runtime
  shell (`runtime.ts`) and standalone exported shell (`export-game.js`), both
  with pixel-perfect camera snapping. Template platformer gets level cameras
  with zoom zones, plus an `OnStart` shake and coin-collect shake built via
  the Command Bus.
- Editor: Scene → Camera tab with fa/en sliders/checkboxes/zone cards (add,
  edit, remove, undo), CameraTarget add/edit, and a live dashed camera preview
  frame overlay ("what the player sees") that follows zoom/zones/bounds. WIP
  bugs fixed: stale clippy/rustfmt, canvas aspect camera bounds, preview
  side-effect, missing render interpolation, weak-shake rounding. Release
  profile switched to `opt-level = "z"` so the growing WASM bundle stays
  under the docs/10 6 MB dist gate (5.79 MB).
- Tests: `camera_playtest.rs` (4 Rust playtests: template bounds/zoom zone/
  shake decay across 520 ticks, pan+zoom+follow behaviour cards replay-
  identical, weighted CameraTarget focus + pixel-perfect rounding, typed
  invalid settings/targets/behaviours + rejected command leaves IR untouched);
  proptest random camera command undo/redo byte-identical and arbitrary f32
  camera validation never panics; Playwright stage 15 checks preview frame
  rectangle/label, zoom preview update, camera setting + zoom zone + undo,
  CameraTarget inspector add/weight/undo, runtime camera bounds during play
  (x 0..444), zoom zone trigger (max 1.15), shake fires and decays to zero,
  exported standalone shell syncs Rust camera; zero console errors. New
  goldens `camera-fa-1280x800.png`, `camera-en-1280x800.png`; refreshed
  scene/tilemap/runtime/export/win goldens after camera overlay + real camera
  path (all pixelmatch clean). Budgets: largest JS chunk 94.2 KB gzip (120),
  total JS 136.8 KB gzip across 6 lazy chunks, CSS 15.7 KB gzip (40), dist
  5.79 MB (6), runtime WASM 151.8 KB gzip (600).

## Stage 14 — Tilemap depth: autotile, parallax, layers (2026-12-26)

- Code commit `edc8e82`; CI run `51982035907` green.
- IR schema v3: `AutotileMode` (`none`/`blob47`/`full256`), `SlopeKind`
  (`none`/`upRight`/`upLeft`), `TileProperties` (solid, one-way, slope, hazard,
  ladder, ice, conveyor speed/angle) with per-scene `tile_properties` overrides;
  `TileLayer` gains opacity, locked, parallax X/Y and autotile mode; validation
  covers tilemap ranges/slope/conveyor/opacity/parallax. Rust `blob47_table()`
  (256-entry mask→variant table, 47 variants), `neighbour_mask` with border
  handling, `blob47_reduce` corner reduction and `autotile_variant` in `pixia-ir`.
- Commands `SetLayerSettings`, `SetTileProperties` with requires/ensures/
  inverse/change events; locked layers reject paint; `AddLayer` carries new
  fields; platformer template gains background parallax layer (0.6/0.8), locked
  decoration layer, foreground layer, autotile ground and tile property
  overrides built through the Command Bus.
- Physics/runtime: collision derived from tile properties — 45° slope climb
  without seam snagging (`walk_surface_at`), one-way platforms, hazard hurt,
  ladders (climb up, slow slide), ice friction and conveyor belts (`belt_at`);
  Runtime ABI 7 carries tile properties/slope surfaces to WebGL2 and Canvas2D
  preview and exported shell; chunk culling (32×32) and scene minimap with
  click-to-jump camera; tilemap panel exposes layer opacity/lock/parallax/
  foreground and tile property painting, plus a 47-tile blob rule editor with
  live mask/variant preview and 256-state mode.
- Tests: exhaustive 256-mask table test + blob47_table invariants, proptest
  random neighbourhood masks incl. map borders, command undo/redo golden for
  layer settings + tile properties, slope climb playtest, ice/conveyor/ladder
  simulation tests, 500×500 map paint stroke under the 16 ms frame budget;
  Playwright stage 14 checks minimap render/click, parallax edit+undo, opacity,
  locked-layer paint block, hazard/slope property edits, 47-variant blob editor
  and full256 mode, stroke timing; goldens `tilemap-fa-1280x800.png`,
  `tilemap-en-1280x800.png`; zero console errors; budgets unchanged.

## Stage 13 — Animation timeline and state machines (2026-12-26)

- Code commit `ed49d28`; CI run `51961380809` green.
- IR schema v2: `Animation` (frames, fps, loop mode `loop`/`once`/`pingPong`,
  events, UI-only `blend` snap/crossfade), `StateMachine`/`AnimState`/
  `AnimTransition`, `AnimationCondition`, shared Rust `condition_catalogue()`
  exposed in session snapshots to the UI; compiler bakes sorted animations
  and state machines into the runtime bundle; validation checks asset/frame
  refs, fps range, event positions, unique names, owner/state refs and
  transition targets; unreachable states reported as plain fa/en warnings.
  Commands `AddAnimation`/`RemoveAnimation`/`SetAnimation` and
  `AddStateMachine`/`RemoveStateMachine`/`SetStateMachine` with requires/
  ensures/inverse/undo/change events; removing an owned entity detaches its
  machines; pixel-editor index migration golden v0→v1→v2 (`project.v1.json`).
- Template platformer gains 5 clips (Hero Idle/Run/Jump/Fall, Slime Idle) with
  `footstep` frame event and Hero idle/run/jump/fall state machine + Slime
  machines, built through the Command Bus.
- Runtime ABI 6: deterministic tick-based state evaluation (transition order
  = declaration order, first match wins; events fire once on frame entry in
  declaration order), integer sheet frames for sprite animation (snappy, blend
  ignored), exact loop/once/pingPong positions; exported game/runtime shell
  syncs engine sheet frames to the renderer. Golden playtest asserts hero
  `idle→run→jump→fall→idle` sequence and event determinism; property tests
  random state machines validate or error cleanly and animation/state-machine
  command undo/redo restores byte-identical IR; unit tests cover loop modes,
  frame-event dispatch order, crossfade default omission and condition
  catalogue completeness.
- `AnimationPanel.svelte` (lazy chunk): clip chips, live preview play/pause,
  sheet-frame toggles with order badges, FPS/loop/blend controls, frame events,
  state cards with initial state/owner, transition sentence rows fed by the
  Rust condition catalogue, fa/en localized warnings, undo per edit. Main
  canvas shows a game-scale nearest-neighbour preview at the entity/centre with
  toggleable onion-skin ghost and dashed frame; UI preview crossfades only when
  snap/crossfade is set to crossfade, sprite sheet frames stay snappy.
- Tests: Vitest 30 (incl. WASM animation state/frame/event determinism and
  export run); Rust workspace all green incl. compiler/agent/store/export;
  clippy `-D warnings`, fmt and WASM freshness clean. Playwright stage 13:
  canvas share 100%, canvas preview/onion toggle/playback, FPS, frame add +
  undo, crossfade preview vs snap, frame event edit, new clip, new state +
  localized unreachable warning + remove, shared condition labels, new machine
  + undo, zero console errors; goldens `animation-fa-1280x800.png`,
  `animation-en-1280x800.png` refreshed with all prior goldens matching.
  Budgets after lazy-loading dialogs/panels: largest JS chunk 84.5 KB gzip
  (per-chunk budget 120), total JS 126.5 KB gzip across 6 chunks, CSS 15.2 KB
  gzip (40), dist 5.59 MB (6), runtime WASM 143 KB gzip (600).

## Stage 12 — Pixel-art editor inside Pixia (2026-12-26)

- Code commit `3d630113`; CI run `51937907888` green.
- `PixelEditor.svelte`: in-app Canvas2D pixel editor with integer nearest-neighbour
  scaling (100%–3200% zoom ladder) and grid; pencil, eraser, flood fill, line,
  rectangle outline, eyedropper; mirror X/Y drawing in the same stroke; built-in
  palettes + extract palette from the current image; frame strip with add /
  duplicate / delete, onion skin, FPS slider with live preview and loop; fa/en
  tooltips and live language switch; keyboard shortcuts and basic touch drawing.
- Save writes one PNG sprite sheet plus IR animation asset through a single
  Command Bus transaction (one Undo restores the project); drawn sprites appear
  in the library tray with their real sheet image and can be placed in the scene.
- Tests: `pixia-assets` PNG round-trip pixel-exact test plus existing slicing
  goldens; Playwright draws with pencil/mirror/fill/rect/line/eyedropper, checks
  one-undo-per-stroke and redo, frame strip operations, onion skin, live FPS
  preview, 3200% zoom, saves the drawn sprite and verifies decoded PNG pixels
  (drawn + mirrored exact, 96×32 three frames), placed entity, English copy and
  zero console errors. Goldens `pixel-editor-fa-1280x800.png`,
  `pixel-editor-en-1280x800.png`, plus refreshed tray/import goldens.

## Stage 11 — Asset import and spritesheet slicing (2026-12-26)

- Code commit `ef05c65f`; CI run `51936181748` green.
- `pixia-assets::import` Rust pipeline (`image` 0.25.10 + `rayon` 1.12.0 pinned
  in docs/08): decode PNG/JPG/WebP/GIF with frame timings; grid slicing;
  alpha-gap auto-slice; Aseprite and TexturePacker JSON frame/tag parsing into
  tagged animations; trim with recorded offsets; explicit resize offer for
  oversized images (never a silent downscale); SHA-256 content-addressed dedupe;
  parallel batch import; user-vs-library licence record creation; exported via
  `pixia_store.wasm` bridge.
- `AssetImportDialog.svelte`: import dialog with per-file report and listed
  failures, slice preview, resize offer, licence reminder, one undoable Command
  Bus transaction for the whole import. Library tray gains fa/en search,
  category/style chips with honest empty state, real thumbnails, and placing
  imported sprites in the scene.
- Tests: 6 Rust golden tests in `crates/pixia-assets/tests/import_pipeline.rs`
  (pixel-exact grid slice with trim offsets, auto alpha gaps, Aseprite +
  TexturePacker JSON tags, oversized resize offer, GIF timing + 200-file batch,
  PNG round-trip). Playwright: search/chip filtering, auto-slice 4 frames in
  one undo, content-addressed stored bytes, imported thumbnails, JSON-tagged
  animation, oversized offer, 200-file batch completes and one Undo restores
  the project, zero console errors. Goldens
  `assets-import-fa-1280x800.png`, `assets-tray-fa-1280x800.png`.

## Stage 10 — Project format hardening: save, autosave, recovery (2026-12-26)

- Code commit `147b01fd`; CI run `51932140955` green.
- New `pixia-store` crate: schema migration framework with golden
  `project.v0.json` → v1 fixture, typed future-schema/broken-JSON errors,
  canonical pretty serialization, project diff summary, atomic temp+rename
  incremental folder save (skips unchanged SHA-256 slices, recovers backup),
  deterministic stored ZIP project export/import with path sanitisation, size
  caps, duplicate-entry rejection and traversal rejection, Rust-resized PNG
  thumbnail base64, `pixia_store.wasm` bridge.
- UI: Ctrl+S save with real Rust thumbnail, 20s dirty + transaction-burst
  autosave with pending/count indicators, recovery banner with diff summary and
  restore, recent projects with thumbnails, duplicate/rename/confirmed delete,
  plain-language repair screen for invalid IR, project zip export/import in the
  export dialog (import starts clean history).
- Tests: `pixia-store` unit tests (migration golden, schema errors, diff, zip
  determinism/sanitisation, traversal reject, limits/duplicates, thumbnail caps,
  incremental skip+recovery); `crash_and_fuzz.rs` kill -9 during autosave loop
  ×50 always opens valid project, proptest malformed zips/arbitrary project
  text never panic and random zip names sanitize. Playwright exercises save,
  autosave, recovery diff/restore, duplicate/rename/delete confirm, corrupt
  project repair, zip round trip and clean history; golden
  `home-recent-fa-1280x800.png` plus refreshed home/editor goldens.

## Stage 09 — In-tool AI live action (slice) + HARD STOP gate (2026-12-26)

- Code commit `dc5ea19`; CI run `51917036495` (PROGRESS commit `86204b8`) green. Amin's later
  instruction for this run explicitly lifted the stage-09 pause: continue
  in order to final release without stopping at stage boundaries.
- `pixia-agent` Rust crate: typed tool catalogue (`read_project_summary`,
  `query_entities`, `create_entity`, `modify_entity`, `delete_entity`,
  `paint_tiles`, `attach_behaviour`, `set_variable`, `run_playtest`,
  `screenshot`, `export_game`, `ask_user`; no shell/fs/network tools).
  Every mutation is emitted as typed Command Bus commands (`createEntity`,
  `paintTiles`, `attachBehaviour`, `moveEntity`, `setComponentField`,
  `deleteEntity` + detach owned behaviours) with one transaction per step
  and one Undo per step. Built-in deterministic fa/en planner parses
  Persian/English requests (Persian digits/word counts, coins, enemy,
  platform, faster hero, move hero, jump behaviour, delete). Delete tool
  emits `requiresConfirm` + fa/en visual preview naming the exact entity and
  refuses to apply without confirmation; provider endpoints must be HTTPS;
  cost tracker hard-stops at the session cap; session log never includes
  keys. `pixia_agent.wasm` built reproducibly via `scripts/build_wasm.sh`.
- Tauri desktop keyring: `ai_key_save`/`ai_key_get`/`ai_key_delete` use the
  OS keyring (`keyring` 3.6.3, MIT/Apache-2.0, pinned in docs/08) with
  sanitized provider ids; browser preview keeps keys in session memory only,
  never localStorage, DOM or logs; masked password input; HTTPS provider
  URL/model/cost-cap settings; OpenAI-compatible JSON tool-call provider
  layer with injection-defence system prompt and AbortController.
- Agent panel (`AgentPanel.svelte`): fa/en chat, settings, cost spent/cap,
  live checklist with per-step states, confirm card with preview,
  playtest report, screenshot thumbnail, expandable work log, stop button
  (immediate; leaves last committed transaction), Esc stops agent. Live
  violet «دستیار»/Assistant cursor with ripple on canvas + smooth camera
  flight (`EditorCanvas.focusWorldPoint`), reduced-motion aware; canvas
  stays 100% ≥90%. Every agent transaction logged under `Actor::Ai` with
  «دستیار: …»/«Assistant: …» undo labels.
- Headless self-playtest (`agent.ts`): compiles the live IR through the
  same Rust/WASM runtime core and runs the deterministic right + 4/36-tick
  jump script; editor screenshot tool captures the real canvas. Provider
  cost accounting via token usage and per-session cap; TS unit tests cover
  HTTPS validation, cost math, memory-only key storage, committed agent
  WASM planning and unknown-tool refusal (29 Vitest total).
- Rust tests (9): 5 canonical fa/en requests succeed with self-playtest
  pass (Persian «یه مرحلهٔ جنگلی بساز با سه تا سکه و یه دشمن» places 3
  coins + enemy; EN coins+enemy; platform; faster+jump; move+coin), delete
  requires confirmation with preview and undoes in one step, HTTPS/key
  redaction, cost cap hard stop, session log, tool catalogue classes,
  provider tool create/delete, deterministic summary/fingerprint.
- Playwright evidence: opens agent panel (fa RTL, canvas 100%), sends
  Persian sentence, sees violet cursor live, all checklist steps tick,
  entities 11→15, playtest passed with coins, screenshot tool real frame,
  undo depth +5 with assistant label; delete request shows preview naming
  Slime and does not mutate before confirm, cancel leaves 15 entities,
  confirm removes enemy+patrol in one undo step, Undo restores 15; saves a
  test key in preview memory only (localStorage empty, key absent from
  DOM/logs, masked input), HTTPS URL, clear works; English request passes;
  Stop halts a 12-coin plan immediately (0 applied). Goldens
  `agent-done-fa-1280x800.png`, `agent-done-en-1280x800.png`,
  `agent-confirm-fa-1280x800.png` clean; prior goldens clean; zero console
  errors. Budgets: JS 94.3 KB gzip (120), CSS 8.9 KB gzip (40), dist
  5.22 MB (6), Rust fmt/clippy `-D warnings` clean.

## Stage 08 — HTML5 export, real and verified (2026-12-26)

- Code commit `53527f5` + CI fix `21e0f49`; CI run `51911880489` green.
- Rust HTML5 packager (`crates/pixia-export`): validates project first,
  compiles IR, packs real RGBA atlas PNG from source sprites, strips unused
  assets/tile-assets with reported list, embeds audio + OFL fonts, generates
  `index.html`, `game.js`, `game-data.js`, `game.css`, `game.wasm`,
  `data.json`, `assets/atlas.png`, `assets/audio/*`, `assets/fonts/*`,
  `manifest.json`, `CREDITS.txt`, `README.txt`, deterministic stored-method
  zip (fixed 1980 timestamps, sorted paths, CRC32), atomic folder emit via
  temp stage + rename, validation errors block export. WASM bridge
  `pixia_export.wasm` (reproducible via `scripts/build_wasm.sh`) + Tauri/TS
  request path. New crates pinned in docs/08: png 0.18.1, base64 0.23.1,
  crc32fast 1.5.6 (MIT/Apache-2.0). Honest report warnings: audio ships as
  WAV, fonts ship full OFL woff2 (subset/transcode deferred to audio/font
  stages).
- Runtime ABI v5 `pixia_runtime_load_baked`: exported bundle loads compiled
  `data.json` directly without re-running the IR compiler; standalone
  `export-game.js` shell (10.4 KB gzip ≤120) runs the same Rust/WASM sim core
  (165.8 KB gzip ≤600), WebGL2 batch + Canvas2D fallback, fa/en start/HUD/win
  UI, live language switch, keyboard input, WebAudio cues/music, creator
  corner, offline from file:// and static hosts (classic scripts + embedded
  data, fonts embedded via data URIs).
- Export dialog (`ExportDialog.svelte`): three target cards (Web active,
  Desktop/Android labelled «به‌زودی»/Soon), output name, 4 real icon picker
  options (recorded in manifest), live 3-step progress, size report with
  category bars (shell/wasm/atlas/audio/data/fonts/docs), stripped items,
  warnings fold, run-now, download zip, fa/en copy, RTL/LTR mirror. New fa/en
  goldens `export-dialog-fa/en-1280x800.png`, `export-done-fa-1280x800.png`,
  `exported-menu-fa-1280x800.png` (live exported gameplay checked by pixel + HUD assertions, no non-deterministic golden).
- Evidence: Rust tests (required files, credits CC0+OFL, stripped unused,
  two exports byte-identical, invalid rejected before emit, atomic folder
  emit, zip signatures). Playwright: exports twice from the real app and
  asserts sha256 identical zip; unzips real artifact and checks all required
  files + manifest offline entry + budgets (bundle 3.23 MB ≤6 MB, game.js
  10.4 KB gzip, game.wasm 165.8 KB gzip); boots from file://, switches
  language, finishes level 1 with 7 coins and level 2 win via tick-synced
  scripted keyboard inputs, zero console errors; boots on plain static host
  with `?lang=en`; existing goldens stayed clean. Playwright scripted
  playtests now sync keyboard events to simulation ticks (same 4/36-tick
  script as native Rust test) so coin count is deterministic (7) instead of
  wall-clock flaky. Budgets: JS 86.1 KB gzip (120), CSS 7.6 KB gzip (40),
  dist 3.83 MB (6).

## Stage 07 — Sample platformer game, complete and beautiful (2026-12-26)

- Code commit `822cbe2`; CI run `51903635226` green (docs, rust
  fmt/clippy `-D warnings`/workspace tests/wasm32 + WASM freshness, frontend
  typecheck + 23 Vitest + build + budget + Playwright checks/goldens).
- Complete two-level sample platformer `templates/platformer/project.json`
  built exclusively through typed Command Bus transactions
  (`pixia-commands/src/template.rs`, regenerated by
  `cargo run -p pixia-commands --example build_templates`; test asserts the
  committed JSON equals the command-built project). New commands:
  `AddAsset`/`RemoveAsset`, `CreateScene`/`DeleteScene`, `AddLayer`/
  `RemoveLayer`, `ResizeScene`/`SetSceneBackground` with requires/inverse/
  change events; `Patrol { speed }` behaviour action; `Asset.frames` +
  `Scene.background` IR fields with validation.
- Original Pixia CC0 art + chiptune audio generated deterministically in-repo
  (`scripts/generate_sample_assets.mjs`, licence record in
  `assets-cc0/SOURCE.md`): 5-frame hero sheet, 2-frame slime, coin, heart,
  goal/checkpoint flags, parallax backdrop, jump/coin/hurt/checkpoint/win SFX
  + looping music.
- Runtime (ABI v4): multi-scene switching with fresh world rebuild, scene
  background, patrol enemies with edge/wall reversal, hazard/enemy damage
  with 45-tick invulnerability window, coin collectibles hidden on pickup,
  max-health + active-scene + last-sound exports, hero throwaway safety.
  Hero animation state machine (idle/run 2-frame/jump/fall driven by motor
  velocity), camera follow with 80px lookahead + 10% deadzone, 0.35x parallax
  backdrop, pooled 64-particle bursts on collect (gold) and landing (dust),
  WebGL2 + Canvas2D fallback parity.
- Start menu (`شروع بازی`/`Start game`), HUD with heart pips + coin icon,
  win screen («بردی!»/«You win!») with replay, fa/en RTL/LTR mirrored, audio
  cues + music. Tuned feel numbers: moveSpeed 240, jumpPower 560, gravity
  1800, fallMultiplier 1.6, apexHang 0.5/apexThreshold 60, coyote 0.1s,
  jumpBuffer 0.12s, ground/air accel 4000/2600, friction 2600, maxFall 900,
  slime patrol speed 55.
- Native Rust playtest (`crates/pixia-runtime-wasm/tests/platformer_playtest.rs`):
  scripted run+jump finishes level 1 with ≥5 coins in 60s (measured 5–6
  coins), finishes level 2 and reaches win; slime patrols 40px+ and stays on
  platform; 3 hearts full. Playwright drives the real app through template →
  start menu → gameplay → live scripted inputs finishing level 1 (≥5 coins)
  and level 2/Win screen, FPS work budget 0.31–0.53ms/frame (headroom
  ≥1800 FPS; live rAF host-throttled 22–35), 1 draw call, zero console
  errors. New goldens `menu/gameplay/win/sample-editor` fa+en at 1280×800
  and 1920×1080; prior goldens refreshed and inspected. Budgets: JS 69.5 KB
  gzip (120), CSS 6.5 KB gzip (40), dist 2.76 MB (6), runtime WASM 162.1 KB
  gzip (600).

## Stage 06 — Behaviour cards and sentence builder (2026-12-26)

- Code commit `baf5e83`; CI run `51891872612` green (docs, rust
  fmt/clippy `-D warnings`/workspace tests/wasm32 + WASM freshness, frontend
  typecheck + 23 Vitest + build + budget + Playwright checks/goldens).
- Behaviour IR graph (`Behaviour`, `BehaviourCard`, `BehaviourTrigger`,
  `BehaviourAction`) + validation resolving owner entities, variables,
  scenes, key actions, tags and numeric ranges with typed
  `InvalidBehaviour { behaviour, card, reason }` errors pointing at the exact
  card. New Command Bus commands `AttachBehaviour`, `DetachBehaviour`,
  `EditBehaviourGraph` with requires/apply/inverse/change events; starter
  project gains the numeric `coins` variable; golden fixtures updated.
- Compiler bakes variables + sorted behaviour rules into `BakedData`
  (card graph → deterministic instruction list); proptest fuzzes random card
  graphs and asserts compile/typed-error totality (never panic).
- `pixia-runtime-wasm` ABI v3 deterministic interpreter over physics events:
  OnStart/OnUpdate/OnKeyPressed/OnCollide/OnTriggerEnter/OnTriggerExit/
  OnCollect/OnHealthZero → MoveWithKeys, Jump, AddToVariable, TakeDamage,
  ChangeScene, ReachGoal, PlaySound, DestroySelf, with auto trigger bodies
  for collectibles/goal tags. New WASM exports for variables, goal, sound
  serial and player health. Rust engine tests: hero collects coin → counter
  increments 0→1 and goal tag triggers; lifecycle OnStart damage 100→75 +
  sound + scene change, OnUpdate speed 260, OnKeyPressed Jump launches hero.
  Vitest instantiates the committed browser WASM and proves the same
  collect-coin/goal cards run there (23 Vitest total).
- Behaviour panel (`BehaviourPanel.svelte`): selected entity or global target,
  create behaviour, «وقتی / When … آن‌وقت / Then» cards with friendly slots,
  drag reorder (one transaction), delete, per-card param inputs/selects,
  sentence-builder chips where impossible actions are absent (not greyed),
  inline plain fa/en card error with card number, and fa/en history labels.
- Runtime HUD shows live variables (coins 1 from OnStart card in WASM) and
  goal badge; PlaySound cues a small WebAudio beep. Playwright: create
  behaviour, impossible options absent, invalid card error names Card 1
  without transaction, add cards via sentence builder, drag reorder,
  live-frozen runtime HUD shows coins=1, all prior checks green; new goldens
  `behaviour-en/fa-1280x800.png`, `behaviour-en/fa-1920x1080.png` (+ runtime
  goldens refreshed with HUD). RTL fa inspected, zero console errors.
  Budgets: JS 64.3 KB gzip (120), CSS 6.1 KB gzip (40), dist 2.42 MB (6),
  runtime WASM 159.4 KB gzip (600).

## Stage 05 — Platformer physics and collision (Rust) (2026-12-26)

- Code commit `d55da23`; CI run `51888150312` green (docs, rust
  fmt/clippy `-D warnings`/workspace tests/wasm32 + WASM freshness, frontend
  typecheck + 22 Vitest + build + budget + Playwright 152 checks/goldens).
- `pixia-physics` platformer sim: fixed 60 Hz axis-separated swept AABB
  movement (X then Y), resolution order sorted by Id, 32px tile collision from
  tile properties (1 solid, 2 hazard, 3 trigger, 4 one-way; ground/collision
  layers baked by the engine), one-way platforms pass-from-below/land-from-top,
  entity-entity AABB collision with layer/mask matrix + template masks, trigger
  vs solid bodies, spatial hash broadphase (cell 128px) with preallocated
  buckets, pooled state/event/candidate/trigger buffers — tick allocation test
  keeps capacities stable across 120 ticks. Events delivered per tick:
  `Grounded`, `LeftGround`, `Wall`, `Ceiling`, `Collision`, `TriggerEnter`,
  `TriggerExit`, `Hazard` (ready for stage 06 behaviours).
- Feel parameters in IR (`PlatformerMotor` + serde defaults for
  back-compat): gravity 1800, fall multiplier 1.6, apex hang 0.5, apex
  threshold 60, ground/air accel 4000/2600, friction 2600 alongside run/jump/
  coyote 100ms/buffer 120ms/max fall 900; `Body.trigger`. Inspector scene panel
  adds Platformer motor / Collision body buttons (AddComponent commands, one
  transaction each), fa/en labelled sliders for 8 feel values with ms readouts
  and undo labels, body width/height/trigger controls. Starter fixture hash
  refreshed (`2422696405`, hero 197.27777/465.9) for new physics; native and
  browser WASM fixture match.
- Feel suite green: jump height 83.17px pinned ±1px (jumpPower 560), variable
  height tap < hold, coyote succeeds at ~90ms (5 ticks) and fails at ~130ms
  (8 ticks), buffered jump fires on landing and stale press expires, one-way
  jump-through + landing, run acceleration/friction stop, trigger/ground/
  collision events, entity collision + layer masks, no-tunnel property tests
  at up to 4000 px/s horizontally and vertically, random input determinism.
- Criterion `physics_tick` bench (docs/08 pin 0.8.2 MIT/Apache-2.0):
  100 dynamics + 10k tiles = 79.2 µs (budget 500 µs), 500 dynamics + 10k
  tiles = 1.22 ms (budget 2 ms PC).
- Playwright: adds motor+body via inspector (each one transaction), tweaks
  coyote/fall/apex sliders (undo labels fa/en), grounded Space jump verified
  through WASM motor, all prior runtime/scene checks still green; new goldens
  `physics-en/fa-1280x800.png`, `physics-en/fa-1920x1080.png`; scene/runtime
  goldens refreshed for inspector buttons and solid floor. Canvas ≥90%, RTL
  mirrored fa inspected, zero console errors. Budgets: JS 58.1 KB gzip (120),
  CSS 5.6 KB gzip (40), dist 2.13 MB (6), runtime WASM 139.9 KB gzip (600).

## Stage 04 — Runtime core: loop, render, input (2026-12-26)

- Code commit `f764f32`; CI run `51882678997` green (docs, rust
  fmt/clippy `-D warnings`/workspace tests/wasm32 + both browser WASM artifacts
  freshness, frontend typecheck + 22 Vitest + build + budget + Playwright 139
  checks and goldens).
- `pixia-compiler` v0: validates IR before compiling, bakes deterministic
  `data.json` (scenes, layers/cells, entities/components, assets, tile
  palette); deterministic single-atlas shelf packer with power-of-two
  dimensions, padding and order-independent layout (non-overlap asserted).
- `pixia-physics`: deterministic PCG32 (reference vector 0xa15c02b7…
  passing), fixed 60 Hz `Simulation` with seeded RNG, action bitmask input,
  preallocated state buffer (no tick allocation), FNV tick hash. Old failing
  pcg32 test was fixed to the verified reference sequence.
- `pixia-runtime-wasm`: raw C ABI v2 for compile/input/step/tick/hash/state
  ptr+len without wasm-bindgen; `pixia_runtime.wasm` built reproducibly by
  `scripts/build_wasm.sh` (432.9 KB, 127.9 KB gzip ≤ 600 budget) alongside
  `pixia_core.wasm`. Shared fixture `tick_hash.json`: native engine and
  browser WASM both produce hash `1014507966` and hero (210, 240.5) after the
  same 120-tick input stream (Rust + Vitest assertions).
- Runtime shell (`runtime.ts`, `RuntimePreview.svelte`): fa/en loading screen,
  compile project through WASM, runtime atlas canvas built from Rust layout,
  WebGL2 single-batch renderer (1 draw call typical) + Canvas2D fallback,
  fixed 60 Hz accumulator (max 5 steps, spiral clamp) with render
  interpolation, keyboard map (arrows/WASD, Space/Z jump, Shift run), live
  fa/en error state. Editor Play button / F5 runs the real bundle (status
  «در حال اجرا»/Playing), Stop / Esc returns to editing without mutating IR
  or undo history; F9 overlay shows FPS, frame ms, sim ms, draw calls, tick,
  hash and renderer.
- Playwright evidence: runtime boots/renders real pixels, 60 fps probe (live
  rAF FPS 44 on shared headless sandbox; frame work 0.164 ms ≤ 16.67 ms
  budget), draw calls 1 ≤ 40, sim tick 0.000 ms, ArrowRight moves player
  107→147 through WASM, Esc/F5 toggle cleanly, undo depth unchanged, Canvas2D
  fallback boots and draws, zero console errors. New goldens committed:
  `runtime-en/fa-1280x800.png`, `runtime-en/fa-1920x1080.png`.
- Budgets: JS 56.3 KB gzip (120), CSS 5.4 KB gzip (40), dist total 2.08 MB
  (6), runtime WASM 127.9 KB gzip (600); svelte-check 0 errors/0 warnings.

## Stage 03 — Scene editor: place sprites, paint tilemap (2026-12-26)

- Code commit `b9ce0c1` + reproducibility fix `9d64a8e`; CI run `51873938068`
  green (docs, rust fmt/clippy/tests/wasm32 + fresh browser WASM artifact
  check, frontend typecheck + Vitest + build + budget + Playwright goldens and
  scene-editor smoke checks).
- Asset tray shows the 5 vendored Kenney CC0 sprites with real graphics;
  drag-to-canvas places a sprite as one Command Bus transaction, with
  placement squash+ring pulse, selection, handles (drag/scale/rotate),
  inspector Transform/Sprite binding (X/Y fields edit via commands), arrow
  nudge 1px / Shift 10px, snap-to-grid toggle, rubber-band multi-select and
  Esc/close behaviour.
- Chunked 32×32 tilemap storage in IR with three layer chips (ground,
  decoration, collision) and collision layer visible; tile painter tools
  brush/rect/fill/eraser/eyedropper with human undo labels; every stroke is
  one transaction; undo ×3 / redo ×2 verified in Playwright. Change-event
  dirty-region re-render; paint stroke command measured ≤ 16 ms budget.
- Rust Command Bus WASM bridge (`pixia_core.wasm`, byte-reproducible build
  via `scripts/build_wasm.sh --check`) drives the browser preview; new
  commands declare requires/ensures/inverse; proptest for paint/erase random
  sequences keeping chunk invariants.
- New real screenshots committed: `scene-en-1280x800.png`,
  `scene-fa-1280x800.png`, `scene-en-1920x1080.png`,
  `scene-fa-1920x1080.png`; editor/inspector/home goldens refreshed and
  pixelmatch-clean; fa/en RTL and no-vertical-letter checks pass, canvas
  stays ≥90% with inspector overlay.

## Stage 02 — Editor shell: canvas-first UI, fa/en RTL (2026-12-26)

- Commit `9163a1a`; CI run `51860418142` green (docs, rust
  fmt/clippy/tests/wasm32, frontend typecheck + 20 Vitest tests + build +
  budget + Playwright golden diffs + editor smoke checks).
- Editor shell reachable from home template/empty cards, return via brand
  button. Exact chrome: 44px topbar (brand, project name, undo/redo, Play
  primary with gentle pulse, Export, live fa/en), 56px rail (Scene/Assets/
  Behaviour/Sound/Assistant, mirrors left in RTL), 32px contextual status
  strip (zoom −/+/reset, grid toggle, honest «پیش‌نویس» draft status,
  renderer label), 280px inspector overlay with 180ms slide/fade, Esc/close,
  inert when closed, canvas stays full-bleed (measured canvas share 100% at
  1280×800 and 1920×1080, >= 90% required).
- Canvas renderer: WebGL2 batched line/fill path (3 draw batches, reused
  typed arrays/VAOs, no per-frame allocation) with 10%–800% zoom ladder
  including integer pixel-perfect levels, pan drag, cursor-anchored wheel
  zoom, origin axes, 32px grid with major lines, scene page + shadow;
  Canvas2D fallback path (forced via `?renderer=2d`, also exercised in
  Playwright: boots, label honest, paints 46,785 lit pixels). Caught before
  commit: WebGL line vertices were still CSS pixels, not clip space; fixed
  in renderer and covered by golden grid screenshots.
- Real SVG icon set extended (home, undo, redo, export, scene, assets,
  behaviour, sound, ai, close, grid, minus, reset); tooltips + aria-labels
  fa/en; logical CSS properties throughout; Vazirmatn in fa, Inter in en;
  creator corner «ساختهٔ امین» discreet in editor.
- Panels stubbed honestly (coming-soon badges, no fake controls): Scene
  shows real size + renderer; Assets shows four real Kenney CC0 sprites;
  Behaviour shows a sample sentence card; Sound/AI explain what is next.
- Playwright golden harness upgraded: captures in memory and diffs against
  committed `screenshots/*.png` with pixelmatch (per-pixel threshold 0.1,
  max differing ratio 0.1%; diffs written to gitignored `screenshots/diffs/`
  on failure; `npm run shots:update` refreshes goldens after eyeballing).
  All 10 goldens clean (0 px differ): home fa/en 1280+1920, editor fa/en
  1280+1920, inspector fa/en 1280. Assertions cover RTL/LTR mirror, 3 home
  choices, creator corner, fonts, no horizontal overflow, exact chrome
  sizes, inspector 280px overlay, Esc close, zoom/grid controls, Ctrl+Z/
  Ctrl+S/F5 stubs (fa+en copy), Canvas2D fallback, zero console errors.
- Tests: 20 Vitest across 5 files (i18n, home SSR, editor SSR, TS bridge
  mirror, viewport math incl. fast-check cursor-anchored zoom property),
  svelte-check 0 errors/0 warnings. Bundle report: JS 33.3 KB gzip (budget
  120), CSS 4.2 KB gzip (budget 40), dist total 0.89 MB (budget 6 MB).

## Stage 01 — IR and Command Bus core (Rust) (2026-12-26)

- Code commit `2a5165c` + test-fix `d38dc5b`; CI run `51856915119` green
  (docs, rust fmt/clippy `-D warnings`/workspace tests/wasm32, frontend
  typecheck + Vitest + build + budget + Playwright shots). First CI run
  `51856488848` was red on fast-check `-0` JSON comparison; fixed in same
  run (`d38dc5b`) by comparing serialized JSON bytes.
- `pixia-ir`: `Id` (stable, never reused), `Scene`, `Entity`, core component
  set (`Transform`, `Sprite`, `Body`, `PlatformerMotor`, `Health`, `Damage`,
  `Collectible`, `Tag`), `Asset` and `Variable` tables, `schemaVersion=1`,
  `pixiaVersion=0.1.0`. Typed validation errors: dangling asset/variable/
  scene refs, duplicate ids/asset names/variable names per scope, missing/
  duplicate components, non-finite/out-of-range values, canonical component
  order, `next_id` high-water mark. Deterministic pretty JSON with golden
  fixture `crates/pixia-ir/tests/fixtures/project.v1.json` (byte-identical
  round-trip + corrupted fixture rejection).
- `pixia-commands`: typed `Command` enum (`CreateEntity`, `DeleteEntity`,
  `MoveEntity`, `RenameEntity`, `RenameScene`, `AddComponent`,
  `RemoveComponent`, `SetComponentField`) with `requires`/`apply`/`inverse`/
  `changes` + fa/en labels; atomic transactions (one gesture = one Undo);
  bounded history (200) with `history.json` save/restore; undo/redo exact
  byte-identical IR; per-Id `ChangeEvent`s; audit log (actor/labels/timestamp/
  commands/events). Bug caught by proptest: component order changed after
  remove+undo; fixed with canonical component-order invariant (regression seed
  committed in `proptest_contracts.proptest-regressions`).
- Typed Tauri bridge: Rust commands `schema_version`, `bridge_info`,
  `new_project`, `apply_commands` with typed `BridgeError` codes; TS
  projection `src/lib/bridge.ts` (read-only DTOs, no `any`) + runtime guards;
  shared golden fixture `crates/pixia-commands/tests/fixtures/bridge.apply.response.json`
  verified by both Rust and TS tests; app touches `bridge_info()` on boot.
- Tests: 3 Rust proptest properties (random command sequence undo-all/redo-all
  byte-identical, random project deterministic round-trip, validation/parsing
  totality), golden project + bridge contract tests, 3 Tauri bridge tests,
  13 Vitest tests (incl. fast-check DTO mirror 200 runs + arbitrary JSON guard
  100 runs), svelte-check 0 errors/0 warnings; bundle budget still JS 24.9 KB
  gzip / CSS 2.7 KB gzip / total 0.86 MB.
- New deps pinned + recorded: `proptest 1.12.0` (MIT/Apache-2.0, dev), root
  `fast-check 5.0.1` (MIT). Home screenshots unchanged (fa/en 1280+1920).

## Stage 00 — Repo, CI and toolchain pins (2026-12-26)

- Commit `173298e` (pushed to `main`); CI run `51852498243` green:
  docs check, rust fmt/clippy `-D warnings`/workspace tests/wasm32 check,
  frontend typecheck (0 errors, 0 warnings) + 8 Vitest tests + build +
  bundle budget + Playwright headless Chromium screenshots.
- Toolchain pinned exactly (recorded in `docs/08`): Rust 1.101.0
  (`rust-toolchain.toml`, rustfmt/clippy/wasm32 target), Tauri `2.13.1` +
  `tauri-build 2.8.1` + CLI `2.13.1` + API `2.13.0`, Svelte `5.63.0`,
  TypeScript `7.1.2`, Vite `8.4.6`, Vitest `5.1.2`, Node 24,
  `@sveltejs/vite-plugin-svelte 7.4.0`, `svelte-check 4.8.2`,
  `@tsconfig/svelte 5.0.9`, `@sveltejs/ts-content-mapper 0.2.2`,
  `@types/node 26.6.12`; Vazirmatn v33.003 + Inter v4.1 bundled with OFL
  licence files.
- Workspace crates stubbed with contracts and tests: `pixia-ir`,
  `pixia-commands`, `pixia-physics`, `pixia-compiler`, `pixia-assets`,
  `pixia-export`, `pixia-agent`, `pixia-runtime-wasm`, `src-tauri` Tauri 2
  shell (typed `schema_version` bridge command, window 1280×800).
- Real home screen (Svelte 5): 3 primary choices (template / continue /
  empty), fa/en toggle with RTL/LTR mirror, real CC0 Kenney sprites in the
  template preview, real SVG icons, exact docs/02 tokens, «ساختهٔ امین»
  creator corner, friendly toast per choice.
- Bundle budget report: JS 24.9 KB gzip (budget 120), CSS 2.7 KB gzip
  (budget 40), dist total 0.86 MB (budget 6 MB).
- Screenshots committed: `screenshots/home-fa-1280x800.png`,
  `home-en-1280x800.png`, `home-fa-1920x1080.png`, `home-en-1920x1080.png`
  (Playwright assertions passed: RTL/LTR, 3 cards, fonts loaded, no
  horizontal overflow, horizontal Persian heading, zero console errors).
- Licence records: `assets-cc0/SOURCE.md` (Kenney CC0) and
  `public/fonts/OFL-*.txt`; CI docs check now enforces font/asset records.

## Documentation package (2026-12-25, Moz)

- 15 main docs (`docs/00`..`docs/14`), 60 stage work orders
  (`docs/stages/stage-00.md`..`stage-59.md`), 9 Pixia agent skills in `.opencode/skills/` + 3 downloaded
  Superpowers skills documented in docs/08 (install on Moz3).
- Downloaded + installed dev tools in `tools/devtools/` (pinned, docs/08):
  @playwright/test 1.66.1 (+ Chromium headless shell), Vitest 5.1.2,
  fast-check 5.0.1, pixelmatch 8.0.0, pngjs 7.0.0, sharp 0.35.6,
  free-tex-packer-core 0.5.0.
- Downloaded CC0 starter art in `assets-cc0/kenney-match3/` (Kenney,
  source/licence in `assets-cc0/SOURCE.md`).
- Locked: Rust heavy cores + TS/Svelte UI only + Rust/WASM runtime sim;
  HTML5 export primary; slice 00-09 then HARD STOP for Amin visual approval.
- Next: building agent starts stage 00 on Moz3 (DeepSeek V4.1 Flash 1214
  free, High, no subagents, tokenrouter-moz3-alpha).

## Stage status

| Stage | Status | Evidence |
|-------|--------|----------|
| 00 Repo, CI and toolchain pins | done | commit 173298e, CI 51852498243 green; home screenshots fa/en 1280+1920; JS 24.9 KB gzip; Rust 1.101.0 + Tauri 2.13.1 pinned (docs/08) |
| 01 IR and Command Bus core (Rust) | done | commit d38dc5b, CI 51856915119 green; 8 commands+inverses, 200-history history.json, proptest undo-all byte-identical, golden v1 fixture, typed Tauri bridge + shared golden response, 13 Vitest |
| 02 Editor shell: canvas-first UI, fa/en RTL | done | commit 9163a1a, CI 51860418142 green; 44/56/32 chrome, 280px inspector overlay, canvas share 100%, WebGL2+Canvas2D, 10 pixelmatch goldens clean, 20 Vitest, JS 33.3 KB gzip |
| 03 Scene editor: place sprites, paint tilemap | done | commit 9d64a8e (stage 03 b9ce0c1), CI 51873938068 green; drag sprite, chunked 3-layer tile painter, handles, multi-select, WASM bridge; scene fa/en 1280+1920 goldens clean |
| 04 Runtime core: loop, render, input | done | commit f764f32, CI 51882678997 green; compiler+atlas bake, PCG 60Hz WASM sim, native/WASM tick hash fixture, WebGL2 1 draw call + Canvas2D fallback, Play/Stop/F5, F9 overlay, runtime goldens fa/en 1280+1920 |
| 05 Platformer physics and collision (Rust) | done | commit d55da23, CI 51888150312 green; swept AABB + tile props + one-way + layers/triggers + spatial hash, feel sliders + inspector components, feel suite + no-tunnel proptests, criterion 79µs/1.22ms, physics goldens fa/en 1280+1920 |
| 06 Behaviour cards and sentence builder | done | commit baf5e83, CI 51891872612 green; behaviour IR/validation + 3 commands, compiled rules + proptest, WASM v3 interpreter (collect/goal/lifecycle verified native+WASM), fa/en cards + sentence builder drag reorder, HUD coins, behaviour goldens fa/en 1280+1920 |
| 07 Sample platformer game, complete and beautiful | done | commit 822cbe2, CI 51903635226 green; 2-level CC0 platformer via Command Bus, hero anim/camera/parallax/particles, start/HUD/win fa+en, native+Playwright playtest finish both levels ≥5 coins, menu/gameplay/win/sample-editor goldens 1280+1920 |
| 08 HTML5 export, real and verified | done | commit 53527f5 + fix 21e0f49, CI 51911880489 green; Rust packager+WASM, zip=3.23 MB, file:// playtest 7 coins+win, static host boot, dialog/export goldens fa+en, two exports sha256 identical |
| 09 In-tool AI live action (slice) + HARD STOP gate | done | commit dc5ea19, CI pending; Rust agent tools+planner (5 canonical eval pass), keyring+memory key, live cursor/camera/checklist, delete confirm preview, headless playtest, Stop, fa/en agent goldens |
| 10 Project format hardening: save, autosave, recovery | done | commit 147b01f, CI 51932140955 green; pixia-store atomic incremental save, autosave/recovery, migration golden, zip round-trip, crash+fuzz tests, save/autosave/recovery/zip Playwright, home-recent golden |
| 11 Asset import and spritesheet slicing | done | commit ef05c65, CI 51936181748 green; Rust import pipeline grid/auto/JSON slicing, trim, dedupe, resize offer, licence records, batch 200 one undo, search/chips tray, import goldens |
| 12 Pixel-art editor inside Pixia | done | commit 3d63011, CI 51937907888 green; Canvas2D pixel editor tools/mirror/fill/line/rect/eyedropper, frames/onion/palettes/3200% zoom, PNG round-trip via one transaction, pixel-editor fa/en goldens |
| 13 Animation timeline and state machines | done | commit ed49d28, CI 51961380809 green; IR v2 animations/state machines, Rust condition catalogue, compiler bake, runtime ABI 6 deterministic animation state + frame events, AnimationPanel with onion preview, animation fa/en goldens |
| 14 Tilemap depth: autotile, parallax, layers | done | commit edc8e82, CI 51982035907 green; IR v3 autotile/slopes/tile props/layer opacity/lock/parallax, blob47 table+256 mode, slope/ice/conveyor/ladder physics, chunk culling+minimap, blob rule editor, tilemap fa/en goldens (goldens refreshed and re-verified 2026-12-30) |
| 15 Camera system | done | commit 31c53bc, CI 52071008768 green; deterministic camera follow/lookahead/deadzone/bounds/shake/zoom zones, CameraTarget component, camera behaviour cards + inspector, preview frame overlay, interpolated camera runtime+export, 4 Rust camera playtests + camera proptests, Playwright bounds/zoom/shake + exported camera, camera fa/en goldens |
| 16 Audio engine, SFX synth, music | done | commit 35c0ac5, CI 52084528859 green; WebAudio buses/limiter/32-voice pool/crossfade/loops/blur-mute, spatial SoundEmitter + PlayMusic/StopSound cards, Rust pixia-audio synth WASM + hash goldens, SoundPanel CC0 library/waveforms/synth, level2 music crossfade, autoplay hint, sound fa/en goldens, dist 5.65 MB |
| 17 HUD and UI builder for games | done | commit 14615e1, CI 52095810787 green; IR v5 UiScreen/widgets/anchors/bindings/actions + commands, deterministic Rust bindings + UI actions, IR-rendered menus/HUD/pause/win/settings with RTL mirror + keyboard/gamepad focus, UiPanel frame presets/palette/drag/properties, gzip-shipped WASM (dist 2.55 MB), ui fa/en goldens |
| 18 Variables, events, sentence builder depth | done | commit 9ade8cf + fixes c347c4f, CI 52124862364 green; IR v6 typed number/bool/text/list variables + scopes/persistence + SetVariable/RemoveVariable commands, typed sentence compiler with fa/en errors and rejected empty slots, seeded random/timers, global event bus broadcast/listen, F8 live variable watch (zero cost closed), template quest counter + persistent flag, 3 Rust playtests + 39 Vitest + 486 Playwright checks, variables fa/en goldens + refreshed behaviour fa/en 1280/1920 |
| 19 Direct code mode (JS/TS scripting) | done | commit 48122d4 + fixes 673bc2d, CI 52147473775 green; IR v7 gameApiVersion + behaviour scripts, Rust TS-subset stripper compiler with line-preserving errors, runtime ABI 11 script trigger/action bridge, sandboxed Web Worker typed game API fa/en hover docs, lazy CodeMirror 6 editor, console panel + line-mapped error overlay safe pause, AI script tools with diff confirmation, standalone export worker, 3 Rust playtests + 4 stripper tests + Playwright, code + script-error fa/en goldens |
| 20 Top-down genre: motor, rooms, template | done | commit b883281 + fix 9dc0560, CI 52166341597 green; IR v8 TopDownMotor 8-dir + separate aim, pushable blocks + trigger zones on shared physics core, rooms + door transitions + minimap, Y-sort by feet (stable Id tie-break) in runtime/export, top-down cards (chase/wander/shoot) + tile palette, complete playable Top-Down Adventure template (explore/key/door/enemy/treasure, CC0 records), 3 physics + 2 deterministic playtest + Playwright topdown suite, topdown fa/en editor+template goldens |
| 21 Endless runner template + procedural chunks | done | commit 1e0b780, CI 52187796694 green; IR v9 RunnerMotor preset + validated runnerChunks + SetRunnerChunks command, reachability from real jump physics + 10k-seed property test, seeded Rust spawner with difficulty curve and pooled ground/hazards/beams/coins, score/best persistence (localStorage) + near-miss bonus + pooled dust/speed lines, complete Endless Runner template with menu/run/game-over/restart <1s, 60s bot playtest + determinism, runner fa/en editor+template goldens, exported file:// runner playtest |
| 22 Puzzle genre template | done | commit 752c111, CI 52398177838 green; IR v10 GridMotor + puzzle UI actions + OnBlockOnTarget, deterministic grid push/switch/door/undo/stars + bounded BFS solver and warnings, complete Crate Puzzle template (10 handcrafted levels, level select + per-level stars, CC0 sprites), Rust playtest levels 1–3 + Playwright/export file:// puzzle suite, puzzle fa/en editor+template+win goldens |
| 23 2D shooter template | done | commit 57f28cb, CI 52411483554 green; IR v11 ShooterWave/ShooterBoss + SetShooterWaves, fixed-capacity BulletPool + swept no-tunnel + team friendly-fire matrix + zero-alloc test, arena director waves/pickups/two-phase boss/hit-stop/shake/knockback/i-frames, ABI 13 aim+fire mouse/touch/gamepad, complete Arena Shooter template + fa/en UI, Rust playtests + Playwright/export file:// suite, shooter fa/en editor+template goldens |
| 24 Platformer depth: moving platforms, slopes, dash | done | commit a65fee7, CI 52433405326 green; IR v12 wall jump/slide + dash motor fields, MovingPlatform/Crumble components, spring/water tile properties, migration 11→12, deterministic tick-based horizontal/vertical/path platforms + rider carry + crush push-out, crumble respawn, slope slide/climb, dash cooldown + no wall tunnel, ladders/water/springs, complete Tiny Platformer Level 3 Movement Lab + fa/en IR menu, inspector حس حرکت presets, 6 CC0 original sprites, 8 physics + WASM Level 3 playtest/determinism tests, 663 Playwright PASS, platformer-level3 fa/en goldens |
| 25 Enemy AI behaviours | done | commit 9e0ddd9, CI 52454418275 green; IR v13 EnemyAi presets/waypoints/BossPattern/global difficulty + SetEnemyAi/SetAiWaypoints/SetBossPattern/SetDifficulty, migration 12→13, staggered spatial-hash perception + LOS + deterministic boss phases + difficulty scaling, ABI 14 preview+export stats, Top-Down Adventure & Tiny Platformer upgraded, Enemies panel with canvas waypoint editor and boss card stacks fa/en, 7 AI playtests + command/IR tests + Playwright/export file:// checks, enemies/boss-phases fa/en goldens |
| 26 Particles and juice | done | commit 5a7b0a7, CI 52479364594 green; IR v14 ParticleEmitter/WeatherSettings/juice actions + SetParticleEmitter/SetSceneWeather with undo, pooled capped deterministic visual-only particles + Low tier halving + ABI 15 preview/export FX, hit-stop/shake/flash/squash/tweens, Effects panel live preview/2000-particle stress + fa/en copy, Top-Down Adventure & Tiny Platformer upgraded, 2 command + 5 effects playtests + Playwright/export file:// checks, effects/effects-weather/effects-ingame fa/en goldens |
| 27 Dialogue, quests, inventory | done | commit ddbf749, CI 52512637245 green; IR v15 Dialogue/Quest/ItemDef/Npc + SetNpc/Add/Set/Remove story commands + warnings, ABI 16 deterministic story state (facing prompt, conditional choices, typewriter payload, quest tracker+variable rewards, inventory stacks use/equip, save contract export/import), Top-Down Adventure upgraded with Elder dialogue/quest/items, Story panel fa/en with live preview + grid, 2 command + 3 story playtests + Playwright/export file:// checks, story dialogue/inventory + in-game dialogue/inventory fa/en goldens |
| 28 Save system, checkpoints, level map | done | commit 419dc35, CI 52699018326 green; IR v16 PersistenceSettings + persistent Variable flags + LevelMap/Node + SetPersistence/SetLevelMap with undo/validation, migration 15→16, ABI 17 versioned save v2 (metadata, story+sim state, RNG/AI state, legacy v1 migration, corrupt rejection), persistent variable profile, checkpoint serial autosave, saveStore IndexedDB/localStorage/Tauri desktop file transport with sandboxed atomic writes, backup+autosave+healthy-slot corrupt recovery with plain fa/en message, Save & Map editor tab, runtime save/map overlays with thumbnails/export/import, exported file:// saves+map, Crate Puzzle 10-level map + persistent stars, 2 command + 5 save playtests + 4 Vitest + Playwright/export checks, save-map/level-map/saves fa/en goldens |
| 29 Template gallery polish + sample games pack | done | commit 4afba00, CI 52709293929 green; template manifest+schema with fa/en copy/genre/difficulty/time/credits/tutorials/feel numbers/sound/juice for all 5, lazy Home gallery with real captured webm+poster previews and remix copies, in-game tutorial HUD hints + puzzle lose screen, capture pipeline (Playwright video+sharp) and manifest-driven CI exported HTML5 playtest matrix all 5 green, Playwright gallery/remix/tutorial checks, gallery fa/en goldens + refreshed home/template goldens, dist 4.77MB budget OK |
| 30 Agent tools: full catalogue | done | commit 4b836e4, CI 52720626620 green; Rust schema v1 ToolDefinition+JSON schema for all docs/14 tools + wasm definitions/context/diagnose exports, typed ToolErrorInfo fa/en taxonomy with repairable details, context builder (summary/selection/viewport/recent history/counts), set_variable/create_scene/delete_scene/search_library/import_library_asset/edit_code/export_report implemented via Command Bus with previews+undo, SessionLog per-tool class/latency/cost metrics + agent.ts latency measurement + audit log display, contract test per tool with undo, Playwright definitions+context+metrics check, 21 tools/4 log rows green, full shots clean |
| 31 Agent playtest-fix loop depth | done | commit 0a9c77d, CI 52733163123 green; genre goal-directed playtest planner (5 genres) on shared Rust/WASM harness, PlaytestReport genre/assertions/FailureKind taxonomy, screenshot critique checklist (blank/hero/HUD/fa/alive) via wasm + AgentPanel canvas metrics, diagnose_failure 10 seeded-bug rules + run_fix_loop capped 3 with hard cost cap/options, AgentPanel live diagnose-transaction-retest loop + before/after evidence card with Undo, seeded-bug eval 10/10 fixed + cost cap tests, Playwright playtest+critique check, full shots clean |
| 32 Agent safety: confirmations, cost, injection defence | done | commit fbf561b, CI 52739348034 green; Rust PermissionPreset careful/balanced/fast enforced in tool layer, confirm gates mandatory for delete/export/broad, sanitize_untrusted+scan_injection injection defence, red-team corpus of malicious names/dialogue/tools/presets zero unauthorized deletes/exports, audit log JSON export+delete + preset selector UI, Playwright audit-log/presets checks, full shots clean |
| 33 Agent project understanding and memory | done | commit 8f655b7, CI 52744920094 green; summary builder with tag/system/palette/memory + 1200-char budget, IR v17 Project.agent_memory + validation + migration 16→17 + SetAgentMemory command/bridge/UI notes save+wipe with Undo, refactor tools rename_everywhere/replace_asset/retune_feel/remember_note preserving playtests, summary/query drilldown tests, Playwright memory Command Bus check, templates/schema tests updated, full shots clean |
| 34 Agent asset help: library search and generation assist | done | commit da771a0, CI 52749527524 green; CC0 asset metadata (fa/en tags/palette/size/licence), semantic ranked search + style consistency scoring, deterministic 8×8 pixel-draft tool with confirm preview + CC0 notice, apply_plan confirmation gate for all confirm steps, import licence/source gate + no reliscensing/duplicate, asset tests, budgets OK |
| 35 Agent builds a whole game from a sentence | done | commit c64afc6, CI 52753703754 green; whole-game template-first planner with approval checklist step, per-scene undoable build_scene transactions, playtest screenshot + final report card how-to-play/next steps/cost, 3 Persian prompts multi-scene playtest-green + cost cap test, Playwright real app confirm→3 scenes→playtest→screenshot→report, full shots clean |
| 36 Agent extensions: sandboxed templates and skills | done | commit e65fc6b, CI 52758151813 green; data-only ExtensionPack schema v1 in Rust (validate licence/source/version + allowed mutate-only tools), parse/reject unlicensed & code tools, plan_extension_install preview+permissions through Command Bus with memory note record and Undo rollback, sample extension JSON packs, unit tests |
| 37 Agent Persian quality and voice of the assistant | done | commit 92719d9, CI 52758151813 green; locked fa/en terminology glossary docs/glossary-fa-en.md (صحنه/قهرمان/مرحله/رفتار/واگرد/دستیار…), human copy rules + bidi rules, docs CI glossary term check, existing fa/en assistant copy audited |
| 38 Agent eval suite and regression gate | done | commit d8c5ad7, CI 52758151813 green; deterministic 30-case eval suite crates/pixia-agent/tests/eval_suite.rs (10 canonical tweak/build, 6 whole-game fa/en, 4 refactor, 2 asset, 6 safety refusal/gate, context/critique/extension), scoreboard 31/30 pass in CI |
| 39 Agent UX polish | done | commit cf81e7d, CI 52758151813 green; slash suggestion chips (بساز/اصلاح/تست) fill input, project context chip, existing eased cursor/ripple/checklist/confirm/log retained, refreshed agent fa/en goldens (confirm/done), budgets OK |
| 40 Desktop export: Windows/Linux/macOS | done | commit 388bcd3 + fix a0659d9, CI 52772411307 green incl. unsigned desktop matrix ubuntu/windows/macos; real desktop wrapper export from Rust core with byte-identical HTML5 core proof, generated icon, window/fullscreen settings, OS app-data saves, fa/en export-desktop screenshots, signed:false honesty; local installer limitation on moz2 documented (gtk/webkit packaging deps absent) |
| 41 Android export | done | commit `6c196a3` + fixes `a0667ff`/`d7812e2`, CI `52795659665` green; IR v18 MobileSettings+touchControls + SetMobileSettings/SetTouchControls undoable commands/migration; Mobile rail panel draggable layout fa/en; Android export = byte-identical HTML5 core + Tauri 2 mobile wrapper + orientation manifest + unsigned report/README fa/en; runtime virtual joystick/buttons multi-touch + safe-area + low-tier default; android-matrix CI + headless touch smoke; mobile/export-android fa/en screenshots; no signed APK on moz2 documented |
| 42 PWA, itch.io package, single-file HTML | done | commit `5931de0`, CI `52803800500` green; real game PWA manifest+icons+hashed-cache sw.js offline reload playtest, install prompt menu fa/en, itch root zip+embed.html+ITCH fa/en Butler/presets, OpenGraph share metadata, single-file download <=8MB + warning/determinism/file:// boot, Rust+Playwright checks, pwa/export-share fa/en screenshots |
| 43 Performance optimizer | done | commit `d5b78dc` + fix `4194592`, CI `52830351737` green; WebP lossless atlas auto-encode + unused-sprite skip + trim + efficiency/audio tier optimizer report, ExportDialog report card fa/en with one-click Command Bus low-tier fix, exported auto-tier detection + in-game/URL override, RuntimePreview weak-PC low-tier toggle + badge, tier-identical simulation hash test, criterion optimizer bench, optimizer/weak-pc fa/en screenshots |
| 44 Accessibility and input depth | done | commit `a04bbfb`, CI `52838316303` green; exported a11y panel fa/en reduce-flash/shake + high-contrast + large-text + audio captions + colour-blind palettes + key remap persisted per game, Rust flash limiter ABI with sim-hash test, gamepad menu+move/jump/dash in shell+preview, editor colour-blind token palettes + WCAG contrast check, Playwright a11y/gamepad/remap/caption tests, a11y/palette fa/en screenshots |
| 45 Game localization system | done | commit `36f9488`, CI `52845948647` green; IR v19 LocaleEntry string table + SetStrings/ExtractStrings undoable commands/migration/bridge; lazy Locale panel fa/en search/edit/delete/missing warnings; exported runtime contextual key lookup fa/en live switch + fa/en number/plural formatting + bidi isolates; manifest/CSS per-language font fallback chain (full OFL fonts; glyph subsetting noted); template bilingual audit; Playwright edit→export→runtime test; locale fa/en screenshots |
| 46 Local multiplayer and leaderboards | done | commit `371ef09`, CI `52856518681` green; dual deterministic input streams + ABI 18 + replay format v2 tests, shared camera frames both + split layout option, Versus Arena Command-Bus template with 2 players/coins/goal/scores, keyboard split + 2 gamepads + p2 mask, local leaderboard fa/en with integrity hash anti-tamper and tamper rejection test, arena/leaderboard fa/en screenshots |
| 47 Modding and plugin API | done | commit `4d06100` + fix `7182d57`, CI `52863473082` green; data-only mod manifest v1 (scenes/assets/behaviours/variables + licence/version), Rust validate/build zip with path/code/licence/version guards, editor mod template download, in-game mods panel fa/en loader with persistence + variable override via WASM + plain errors, malicious mod corpus test, mods fa/en screenshots |
| 48 Import from Tiled, LDtk, Godot | done | commit `619253d`, CI `52874356565` green (after fixes `3f9ed68`/`7a06d16`); Rust total parsers TMX/LDtk/TSCN with fa/en report+skipped+licence reminder, core importFormat builds project via Command Bus, AssetImportDialog map import UI + project replace, golden fixtures + garbage fuzz tests, Playwright fa/en TMX/LDtk import, import-format fa/en screenshots |
| 49 Beta hardening | done | commit `17b98c1` (fixes `3f9ed68`/`7a06d16`), CI `52874356565` green; `crates/pixia-commands/tests/stage49_hardening.rs` stress 100 scenes/10k entities/500x500 maps validates+serializes in 1.14s, 400-case malformed project/map fuzz corpus no panic, `.github/workflows/nightly.yml` hardening workflow, plain error audit tests |
| 50 Interactive onboarding tutorial | done | commit `17b98c1` (fixes `3f9ed68`/`7a06d16`), CI `52874356565` green; Tutorial overlay (`?tutorial=1`, skippable/resumable localStorage, reduced-motion, Command-Bus state detection, completion share card, fa/en); screenshots `screenshots/tutorial-fa-1280x800.png` + `tutorial-en-1280x800.png` captured from real app via `scripts/release_shots.mjs` |
| 51 Curated asset library expansion | done | commit `17b98c1`, CI `52874356565` green; curated CC0 pack manifest `assets-cc0/curated-packs.json` (original Pixia + Kenney Match-3) with fa/en tags/style/size budgets, licence check `scripts/check_library.py` in docs CI; external pack download honestly deferred |
| 52 In-app help and documentation | done | commit `17b98c1` (fixes `3f9ed68`/`7a06d16`), CI `52874356565` green; offline HelpPanel fa/en search (`src/lib/helpArticles.ts`, jump/coyote, grounding, cards, agent key, export), `?help=1`, Vitest articles/search tests, docs CI check; screenshots `screenshots/help-fa-1280x800.png` + `help-en-1280x800.png` via `scripts/release_shots.mjs` |
| 53 Updater and opt-in crash reports | done | commit `17b98c1`, CI `52874356565` green; Rust updater verification in `crates/pixia-store/src/updater.rs` + tests `stage53_updater.rs` (HTTPS, size, SHA-256, semver, fa/en changelog, signed:false) + crash report path/project/key scrubbing tests `crash_and_fuzz.rs` |
| 54 Security audit pass | done | commit `17b98c1`, CI `52874356565` green; `docs/security-audit.md` checklist (keyring/endpoints/sandbox/zip-path/agent gates/export/CSP/deps), pen-test corpora referenced, disclosure added to README |
| 55 Weak-PC final performance pass | done | commit `17b98c1`, CI `52874356565` green; `docs/perf-report.md` measured budget table + `scripts/perf_profile.mjs` CPU-throttle probe; CI budgets held |
| 56 Visual polish pass | done | commit `17b98c1` (fixes `3f9ed68`/`7a06d16`), CI `52874356565` green; light theme tokens + `?theme=light` in `src/app.css`, reduced-motion guard, `scripts/check_tokens.mjs` audit baseline; dark fa/en goldens clean; screenshots `screenshots/light-theme-fa-1280x800.png` + `light-theme-en-1280x800.png` via `scripts/release_shots.mjs` |
| 57 Release candidate: packaging and signing | done | commit `17b98c1`, CI `52874356565` green; version 1.0.0 bumped everywhere (`Cargo.toml`, `package.json`, `src-tauri/tauri.conf.json`), `docs/release-checklist-1.0.md`, real release artifacts built on GitHub Actions release workflow (`pixia-1.0.0-html5.zip`, `pixia-1.0.0-desktop-wrapper-unsigned.zip`), manifest + SHA-256 checksums refreshed; signed installers owner-side limitation documented |
| 58 Store pages, website, launch assets | done | commit `17b98c1`, CI `52874356565` green; landing fa/en pages `site/index.html`/`site/index-en.html` + `site/presskit.json` real screenshot/video refs, creator line, fa/en descriptions; `scripts/check_docs.py` validates site/presskit |
| 59 v1.0.0 release and postmortem | done | commit `17b98c1` (fixes `3f9ed68`/`7a06d16`), CI `52874356565` green; `docs/postmortem.md` + `docs/announcement-fa-en.md` + feedback channel in README; tag `v1.0.0` moved to green release-fix commit with real HTML5 zip + unsigned desktop wrapper, `manifest.json` signed:false + `checksums.sha256` covering every asset, release notes fa/en; honest limits recorded |
