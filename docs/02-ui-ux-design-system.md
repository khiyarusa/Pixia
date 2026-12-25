# 02 — UI/UX and design system

## The feel (owner taste, locked)

Pixia feels like a toy box that is secretly a professional tool: spacious,
tidy, alive, animated — and never crowded. A beginner's brain must not hang.
Every screen answers three questions instantly: *where am I, what can I do,
what happens if I press this.* If a screen needs explaining, redesign it.

Hard rules:

- **Canvas ≥ 90% of the window** in the scene editor. Narrow top bar (44 px)
  and narrow right bar (56 px icon rail, expands to a 280 px panel on demand),
  VS Code-like. In RTL (Persian) the rail mirrors to the left correctly —
  layout uses logical properties (`inset-inline-start`), never hard left/right.
- **Max 3 primary choices per screen.** Everything else lives behind one
  clearly-labelled "بیشتر / More" or in the inspector of the selected thing.
- **Advanced is hidden, not removed.** Power is one click deeper, never in
  the beginner's face, never deleted.
- **Real graphics only.** Real SVG icons (drawn, consistent stroke), real
  sprite previews, real thumbnails. Emoji as icons is forbidden. Raw coloured
  rectangles pretending to be a game are forbidden in templates and screenshots.
- **Alive motion**: panels slide/fade (160–220 ms, ease-out), cards lift on
  hover, the Play button pulses gently, placing an object gives a soft squash
  + ring, tiles paint with a tiny pop. Motion is information, not decoration:
  it shows what changed and where things went.
- **Discreet creator corner**: «ساختهٔ امین» small, bottom corner of the home
  screen and About — never shouting, always present.
- **Human Persian copy.** Short, warm, spoken-style where natural:
  «بازی‌تو بساز», «اجرا کن», «ذخیره شد». Never AI-sounding filler like
  «به‌صورت کاملاً آفلاین برای ویندوز…». English copy equally plain.
- **No vertical letter-under-letter text, ever.** Persian shaping/RTL bugs
  are release-blocking; every visual stage screenshots fa + en (docs/09).

## Layout skeleton (editor)

```
┌──────────────────────────────────────────────────────────────┐
│ Top bar 44px: logo Pixia · project name · undo/redo ·        │
│               ▶ Play (primary) · Export · language fa/en      │
├───────────────────────────────────────────────┬──────────────┤
│                                               │ Right rail   │
│              CANVAS (≥90% area)               │ 56px icons:  │
│        scene / tilemap / animation / UI       │ صحنه، دارایی، │
│                                               │ رفتار، صدا،   │
│                                               │ هوش مصنوعی    │
├───────────────────────────────────────────────┴──────────────┤
│ Bottom strip 32px (contextual only): zoom, grid, layer,      │
│ status («ذخیره شد ✓» / saving…), FPS in preview              │
└──────────────────────────────────────────────────────────────┘
```

- Inspector opens as an overlay panel from the rail (280 px), canvas shrinks
  gracefully; closing it returns to ≥90% canvas. Inspector never permanently
  eats the canvas.
- Home screen: big friendly template cards (real playable previews, animated
  on hover), "ادامهٔ بازی قبلی", "بازی خالی". Three primary choices, exactly.
- Dialogs: one primary action, one cancel, plain words, preview of effect
  for destructive actions. No dialog with five buttons.

## Design tokens (exact, do not improvise per screen)

### Colour (dark-first, light theme stage 56)

| Token | Value | Use |
|-------|-------|-----|
| `--bg` | `#14161d` | app background |
| `--surface` | `#1d2029` | panels, cards |
| `--surface-2` | `#262a36` | raised cards, inputs |
| `--border` | `#343947` | hairlines |
| `--text` | `#f2f3f7` | primary text |
| `--muted` | `#a6abc0` | secondary text |
| `--accent` | `#ffb020` | primary actions, Play (warm banana-amber, owner's colour) |
| `--accent-ink` | `#1a1405` | text on accent |
| `--good` | `#3ecf6e` | success, saved, playtest pass |
| `--bad` | `#ff5d5d` | errors, destructive |
| `--info` | `#4da3ff` | links, AI cursor, selection |
| `--ai` | `#b78cff` | AI agent presence (cursor, checklist) — always distinct from user selection |

Contrast: text on surface ≥ 7:1, muted ≥ 4.5:1, accent-ink on accent ≥ 7:1.
Colour is never the only signal (icons + words accompany status).

### Typography

- Persian: **Vazirmatn** (SIL OFL 1.1), bundled, weights 400/600/800.
- English/Latin: **Inter** (SIL OFL 1.1) or system fallback; numbers tabular.
- Scale: 12 caption / 13 body-small / 14 body / 16 subtitle / 20 title /
  28 hero. Line-height 1.6 for Persian body, 1.45 Latin. No text below 12 px.
- Code: JetBrains Mono (OFL) or ui-monospace fallback, 13 px.

### Spacing, radius, elevation

- Spacing grid 4 px; panel padding 16; card padding 14; gap between cards 12.
- Radius: 10 cards, 8 buttons/inputs, 999 pills. Canvas objects keep game art
  style; editor chrome is consistently rounded, never sharp-cornered mix.
- Shadows: one soft level for panels (`0 8px 28px rgb(0 0 0 / .35)`), one for
  dialogs. No stacked shadow soup.

### Motion

| Interaction | Duration | Easing |
|-------------|----------|--------|
| Panel open/close | 180 ms | ease-out cubic |
| Card hover lift | 120 ms | ease-out |
| Object place squash+ring | 220 ms | spring-ish overshoot 1.04 |
| Tile paint pop | 90 ms | ease-out |
| Screen transition | 200 ms | fade+4px rise |
| AI cursor travel | 300–600 ms | ease-in-out, path visible |
| Toast in/out | 160/240 ms | ease-out |

`prefers-reduced-motion` disables non-essential motion. Motion never blocks
input; everything is interruptible.

## Interaction patterns per authoring method

- **Scene editor**: drag from asset tray onto canvas, drag to move, handles
  for scale/rotate, snap to grid (toggle, default on for tiles, off for free
  sprites), multi-select with rubber band, arrow-key nudge (1 px, Shift=10).
- **Tile painter**: brush, fill, rectangle, eraser, eyedropper; autotile
  preview live; layer switcher is 3 big chips max visible (زمین/تزئین/برخورد).
- **Behaviour cards**: card = «وقتی … آن‌وقت …» (when/then) with big friendly
  slots; drag cards to reorder; a card always reads as a sentence in fa/en.
- **Sentence builder**: dropdown chips inside a sentence; impossible choices
  are absent, not greyed mysteries.
- **Animation timeline**: frames strip, onion skin, FPS slider with live
  preview, state machine as friendly boxes+arrows (ایستاده ←→ دویدن).
- **Forms**: inspector fields with units and sane ranges; every numeric field
  has a slider twin for play-feel tuning (gravity, jump power, speed).
- **Direct code**: CodeMirror 6 lazy-loaded, only when opened; code is a view
  over the same behaviour IR where possible, escape hatch where not.

## States every screen must design

Empty (friendly illustration + one action), loading (skeleton, never spinner
alone > 1 s), error (plain words + retry + details fold), success (quiet
confirmation, auto-dismiss), offline (AI unavailable ≠ editor broken).
Keyboard: full shortcut map (docs/14), focus visible always, Esc closes the
topmost thing, Ctrl+Z/Y undo/redo everywhere, Ctrl+S save, F5/▶ play.

## RTL specifics

- `dir=rtl` for fa, logical CSS properties everywhere, icons that imply
  direction (back, undo, play-progress) mirror; icons that don't (save,
  trash) don't. Canvas game coordinates never mirror — only chrome does.
- Mixed fa/en strings (file names, code) use bidi isolation (`<bdi>`).
- Numbers in Persian UI: Persian digits in prose, Latin digits in numeric
  fields/code. Dates Jalali in fa UI where shown.
- Screenshot tests cover fa home, fa editor, fa inspector, fa dialog at
  1280×800 and 1920×1080 (docs/09). Letter-under-letter = fail.

## Accessibility floor

Focus ring 2 px `--info`, targets ≥ 36 px (44 for primary), labels on every
icon button (tooltip + aria-label fa/en), colour-blind-safe status (icon+word),
reduced-motion support, UI zoom 90–130% without layout breakage.
