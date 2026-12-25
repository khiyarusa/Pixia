---
name: tilemap-scene-editor
description: Scene editor, tile painting, autotile, behaviour cards, sentence builder UX. Load for editor-authoring stages.
---

# tilemap-scene-editor

- Every gesture = one Command Bus transaction; drag/paint never mutate IR directly.
- Max 3 primary choices per screen; advanced hidden one click deeper (docs/02).
- Tile layers: ground/decoration/collision/foreground; chunked 32x32 storage; autotile in Rust, all 256 masks correct.
- Behaviour cards read as fa/en sentences (when/then); impossible choices absent, not greyed.
- Snap, multi-select, nudge, eyedropper, fill: keyboard + mouse + touch basics all work.
- Place/paint feedback animation 90-220ms, interruptible, reduced-motion respected.

## Checklist before claiming done

- [ ] Deliverable works in the real running app/export, not only tests
- [ ] fa + en screenshots checked (RTL, no vertical-letter bug) if visual
- [ ] Budgets in docs/10 respected; numbers recorded if perf-relevant
- [ ] Commit pushed, CI green, PROGRESS.md evidence written
