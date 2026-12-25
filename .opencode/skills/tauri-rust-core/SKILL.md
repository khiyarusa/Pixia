---
name: tauri-rust-core
description: Rust core + Tauri shell for Pixia: IR, Command Bus, compiler, packaging. Load for any Rust/Tauri stage.
---

# tauri-rust-core

- Heavy work is Rust (docs/01 language split). TS is UI only; never reimplement a Rust algorithm in TS.
- Crates: pixia-ir, pixia-commands, pixia-physics, pixia-compiler, pixia-assets, pixia-export, pixia-agent, pixia-runtime-wasm, src-tauri. Respect dependency direction in docs/01.
- Every command: requires/ensures/inverse/fa-en label. Validation before apply; typed errors, never panic on user data.
- Deterministic serialization: sorted keys, stable float formatting, byte-identical round-trip (property test).
- UI thread never blocks >8ms: heavy jobs on worker threads with progress + cancellation.
- Tauri bridge messages are typed + versioned; no any, no ad-hoc JSON.
- Pin versions in docs/08 same commit as adding any crate/tool; record licence.
- cargo fmt + clippy -D warnings + cargo test green before claiming a stage done.

## Checklist before claiming done

- [ ] Deliverable works in the real running app/export, not only tests
- [ ] fa + en screenshots checked (RTL, no vertical-letter bug) if visual
- [ ] Budgets in docs/10 respected; numbers recorded if perf-relevant
- [ ] Commit pushed, CI green, PROGRESS.md evidence written
