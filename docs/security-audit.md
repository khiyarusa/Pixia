# Security audit pass — stage 54

Audit date: 2026-12-31 (Pixia 1.0.0). Scope: API keys, endpoints, sandbox,
zip/path handling, agent gates, export bundle, CSP, dependencies.

| Area | Finding | Status |
|------|---------|--------|
| API key storage | Browser preview keeps key in memory only; desktop uses OS keyring command; tests prove key never in localStorage/DOM/audit log | Pass |
| Endpoints | Provider URL defaults to HTTPS; updater rejects non-HTTPS manifests (stage 53 test) | Pass |
| Script sandbox | User JS runs in Web Worker with DOM/fs/network hidden; CPU budget stops infinite loops; no Node/global escapes | Pass |
| Zip/path | Project/store/import zip rejects `..`, absolute paths, duplicates and size bombs; mod validator rejects unsafe paths | Pass |
| Agent gates | Permission presets force confirm for careful; delete/export/broad mandatory under all presets; prompt injection text sanitized/flagged as data | Pass |
| Export bundle | Deterministic bundle, no secrets/keys copied; single-file/mod zip size caps; licences embedded in CREDITS | Pass |
| CSP | Tauri shell ships with local assets only; exported offline game makes no network requests | Pass (note: CSP tightening tracked for v1.1) |
| Dependencies | Pinned exact in package-lock.json/Cargo.lock; docs/08 rows for every tool/crate; no new runtime deps in 1.0 late stages | Reviewed |

Pen-test corpora live in `crates/pixia-commands/tests/stage32_safety.rs`,
`stage47_mods.rs`, `stage48_import.rs`, `stage49_hardening.rs` and
`crates/pixia-store/tests/stage53_updater.rs`.
Responsible disclosure: open a private GitHub security advisory or issue on
`khiyarusa/Pixia`; please do not publish exploit details before a fix.
