# 11 — Security and privacy

## Principles

Pixia is a local-first desktop app. Projects live on the user's disk. The
only network traffic ever: the user's own AI provider (their key), opt-in
update check, opt-in crash report. No analytics, no tracking, no accounts.

## API key handling

- User's AI key stored in the **OS keyring** (Windows Credential Manager /
  macOS Keychain / Linux Secret Service) via the `keyring` crate. Never in
  project files, settings JSON, logs, screenshots, or this repo.
- Key is sent only to the provider endpoint the user configured, over HTTPS.
  Endpoint URL is user-visible and editable; non-HTTPS endpoints warn loudly.
- Cost cap per session + usage display; key can be deleted in one click.

## Sandboxing

- User game scripts run in an isolated worker/context with a typed game API
  only: no DOM access to editor, no filesystem, no network, no `eval` of
  remote code. Script errors surface in the game log, never crash the editor.
- Imported projects/assets are untrusted input: parsers are total (no panic
  on malformed files), paths are sanitised (no `../` escapes out of the
  project folder), archive extraction is size-capped (zip-bomb guard),
  image/audio decoders run with dimension/duration caps.
- The in-tool AI has no shell, no filesystem tools outside the project, no
  network tool. Its full tool list is docs/14; anything not listed is
  impossible, not merely discouraged. Prompt injection via asset/dialogue
  text is treated as data (docs/07, stage 32 tests).
- Exported games: no eval of remote code, CSP-friendly bundle, save data
  namespaced per game, no fingerprinting, no external requests by default.

## Privacy

- Crash reports opt-in, shown to the user before sending, stripped of project
  content and paths. Update check sends only Pixia version + OS.
- Agent session logs stay local; user can export/delete them.
- Templates and library assets carry licence records (docs/06); exported
  credits generated automatically.

## Release security

Signed installers where the platform allows (stage 57), checksums published,
dependencies pinned + `cargo audit` / `npm audit` in CI from stage 00,
no secrets in repo enforced by CI grep + gitignore discipline.
