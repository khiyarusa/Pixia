---
name: asset-license-import
description: Asset library, import pipeline, licence records, pixel editor, audio assets. Load for asset stages.
---

# asset-license-import

- Licence law (docs/06): no copyrighted asset distributed; CC0 first; every library asset has complete licenses.json record or it does not ship.
- Downloaded starter art: assets-cc0/kenney-match3 (Kenney CC0). Expand pack-by-pack verifying licence on source page, record date+sha256+URL.
- User imports recorded licence=user; reminder copy on first import; never silently relicense.
- Import is undoable command; dedupe by sha256; trim offsets recorded; oversized = resize offer, not silent downscale.
- Shipped image/atlas processing is Rust; sharp/free-tex-packer-core are dev references only (docs/08).
- Export auto-generates CREDITS.txt from used assets' records.

## Checklist before claiming done

- [ ] Deliverable works in the real running app/export, not only tests
- [ ] fa + en screenshots checked (RTL, no vertical-letter bug) if visual
- [ ] Budgets in docs/10 respected; numbers recorded if perf-relevant
- [ ] Commit pushed, CI green, PROGRESS.md evidence written
