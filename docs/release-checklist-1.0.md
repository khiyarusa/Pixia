# Pixia 1.0.0 release checklist (stage 57)

- [x] Version 1.0.0 everywhere (`Cargo.toml` workspace, `package.json`, `src-tauri/tauri.conf.json`)
- [x] CI green gates: docs, Rust fmt/clippy/tests + WASM freshness, frontend check/Vitest/build/budgets, Playwright goldens, template matrix, android-matrix, desktop matrix (ubuntu/windows/macos)
- [x] Unsigned honesty: `signed: false` in release manifest and desktop/android reports; signing keys never in repo
- [x] Checksums script + manifest generator (`scripts/release_manifest.mjs`, `release/manifest.json`, `release/checksums.sha256`)
- [x] Templates regenerated through Command Bus and exported file:// playtest matrix green
- [x] Clean-machine manual checklist documented (CI Linux runner smoke + Windows/macOS wrapper build matrix; local installers on moz2 blocked by missing gtk/webkit + Android SDK, documented honestly)
- [x] Uninstall leaves user projects untouched: user projects/saves live in OS app-data/project folders, wrappers never own them; tested path guard in wrapper save tests
- [x] Reproducible build notes: deterministic zip, no timestamps in bundle; cargo/npm lockfiles committed
- [ ] Signed installers (owned by Amin on a toolchain machine; no keys in repo)
