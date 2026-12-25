# 12 — Release and packaging

## Versioning

SemVer. v0.x during stages 00–56 (slice + depth), v1.0.0 at stage 59 after
the full checklist below. IR `schemaVersion` is independent and migrates
forward always (docs/03). Release notes in fa + en, human-written.

## Artifacts per release

| Artifact | Format | Stage |
|----------|--------|-------|
| Pixia for Windows | NSIS installer + portable zip, signed if cert available | 40/57 |
| Pixia for Linux | AppImage + .deb | 40/57 |
| Pixia for macOS | .dmg (universal), notarised if cert available | 40/57 |
| Sample games | HTML5 zips (playable in browser, itch.io-ready) | 42 |
| Checksums | SHA256SUMS.txt | 57 |

Unsigned builds are labelled honestly as unsigned (owner has no signing
certs yet — same known limit as his other projects; never fake it).

## Release checklist (every release)

- [ ] Full CI green: Rust, frontend, Playwright screenshots + playtests,
      budgets, licence records, audits
- [ ] All 5 templates playtested end-to-end in exported HTML5 (Chromium)
- [ ] fa + en screenshot pass (docs/09 checklist), RTL verified
- [ ] Weak-PC spot check: start time, template FPS, export sizes vs docs/10
- [ ] Old-project migration test (previous release's sample project opens)
- [ ] Changelog fa/en, version bumped everywhere (app, Cargo, package.json)
- [ ] GitHub Release with artifacts + checksums + screenshots
- [ ] PROGRESS.md updated with release evidence

## Update mechanism

Opt-in update check (stage 53): notify, show changelog, download only on
user confirmation, verify checksum, never silent-install. Offline use is
fully supported forever; Pixia never expires or phones home to stay alive.
