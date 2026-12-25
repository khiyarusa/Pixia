# 06 — Assets, licences, import, pixel-art editor

## Licence law (locked)

- **No copyrighted asset is distributed with Pixia or inside templates.**
  Ever. No "probably fine", no ripped sprites, no famous characters.
- Built-in library = CC0 first (Kenney and peers), then CC-BY with automatic
  credit generation. Every asset carries a record in `assets/licenses.json`:
  `{ id, file, title, author, sourceUrl, licence, licenceUrl, downloadedAt,
  sha256 }`. An asset without a complete record cannot enter the library or
  a template — enforced by a CI check over the repo and by the import flow.
- Exported games auto-generate `CREDITS.txt` from licence records of assets
  actually used. CC0 needs no credit; Pixia credits anyway (good manners,
  zero cost) unless the user removes it.
- User-imported assets are the user's responsibility; Pixia shows a one-line
  reminder on first import («فقط فایلی رو بیار که اجازهٔ استفاده‌ش رو داری»)
  and records them as `licence: "user"` — never silently relicensed.

## Downloaded starter assets (already vendored, see docs/08)

`assets-cc0/kenney-match3/` in this repo: Kenney starter-kit sprites (tiles,
gems, particles, cursors, background), CC0 for the art, MIT for the kit code
(we ship only art + licence files). Source, commit and dates recorded in
`assets-cc0/SOURCE.md`. These seed the slice's sample game so stage 07 never
waits on art. Stage 11/51 expand the library from kenney.nl packs (Pixel
Platformer, UI Pack, Interface Sounds, Music Jingles…) with the same record
discipline — download, verify licence on the pack page, record, commit.

## Asset library UX

- Tray inside editor: search (fa/en keywords), category chips (شخصیت، زمین،
  دشمن، آیتم، صدا، موسیقی), style filter (پیکسلی/نرم), drag straight onto
  canvas. Every thumbnail is the real asset, animated if it animates.
- One-click "add to project" copies the file into the project `assets/` with
  its licence record. Projects are self-contained; deleting Pixia's library
  never breaks a project.
- Sounds preview on hover/click; music previews with a stop button; waveforms
  drawn for audio assets. No asset is a mystery box.

## Import pipeline (pixia-assets, Rust)

| Input | Handling |
|-------|----------|
| PNG/JPG/WebP image | Decode, trim transparent borders (record offset), optional slice grid (rows×cols or auto-detect by alpha gaps), palette info |
| Spritesheet + JSON (TexturePacker/Aseprite format) | Parse frames/tags → animations automatically |
| GIF | Frames → animation, timing preserved |
| WAV/MP3/OGG | Loudness-normalise option, trim silence option, transcode on export |
| Tiled `.tmx` / LDtk `.ldtk` | Tilemap + layers + entities import (stage 48) |
| Folder drop | Batch import with per-file report; failures listed, never silent |

Import is a command (undoable), files land in `assets/` with content-hash
names + friendly display names, duplicates detected by sha256. Oversized
images (> 4096 px) get a resize offer with preview, not a silent downscale.

## Atlas packing

Rust packer (shelf/skyline hybrid, padding 2 px, power-of-two optional,
multi-atlas spill), runs on export and incrementally in editor preview.
Downloaded dev tool `free-tex-packer-core` (MIT, docs/08) is the reference/
fallback during development; the shipped packer is Pixia's own Rust code so
export has no Node dependency. Atlas budget: template game ≤ 2 atlases of
2048², draw calls per layer ≈ 1 (docs/10).

## Pixel-art editor (stage 12, inside Pixia)

Canvas with pencil/eraser/fill/line/rectangle/eyedropper, palette strip
(built-in palettes + extract-from-image), onion skin for animation frames,
mirror draw (X/Y), zoom to 3200% with pixel grid, frame strip synced with
the animation timeline. Reference implementation studied: Piskel
(Apache-2.0, docs/08) — Pixia's editor is original code in Svelte/Canvas,
informed by Piskel's UX, not a copy. Saving writes PNG + IR animation data
through the Command Bus like everything else.

## Sound design tools

Built-in tiny SFX synth (stage 16): preset buttons (پرش، سکه، ضربه، انفجار…)
with pitch/length sliders, rendered to WAV via Rust — so a beginner game
sounds alive with zero downloads. Music: CC0 loops in library + user import;
no AI-generated music shipped without licence clarity.
