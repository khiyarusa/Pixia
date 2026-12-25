---
name: export-html5-desktop
description: Export pipeline: HTML5 folder/zip, desktop, Android, PWA/itch, packaging determinism. Load for export stages.
---

# export-html5-desktop

- One runtime bundle everywhere (Rust/WASM sim + thin TS shell); wrappers differ, behaviour does not (docs/04).
- HTML5 runs file:// and static host, offline, relative paths, loading screen <100ms, fa/en.
- Compiler deterministic: same IR = byte-identical bundle (hash test); strip unused with report; atomic emit.
- Budgets: shell <=120KB gzip, WASM <=600KB gzip, template <=6MB (docs/10).
- Playwright playtest on exported folder is mandatory evidence; zero console errors.
- Unsigned builds labelled honestly; checksums published; CREDITS.txt generated.

## Checklist before claiming done

- [ ] Deliverable works in the real running app/export, not only tests
- [ ] fa + en screenshots checked (RTL, no vertical-letter bug) if visual
- [ ] Budgets in docs/10 respected; numbers recorded if perf-relevant
- [ ] Commit pushed, CI green, PROGRESS.md evidence written
