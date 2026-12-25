---
name: visual-qa-gate
description: Screenshot evidence and Amin's visual gate: Playwright goldens, fa/en RTL checklist, alive-not-mockup. Load for visual stages.
---

# visual-qa-gate

- Real screenshots from real build via Playwright (tools/devtools, docs/08); pixelmatch diff; animation frozen by test flag.
- Checklist docs/09: canvas >=90%, fa shaping/RTL, NO vertical letter-under-letter text, real SVG icons, no emoji icons, <=3 primary choices, creator corner, alive look.
- Capture fa+en at 1280x800 and 1920x1080; light/dark when theme exists.
- Golden updates: eyeball diff + reason in PROGRESS.md; never blind-accept.
- After stage 09 HARD STOP: screenshots committed, wait for Amin approval before stage 10.

## Checklist before claiming done

- [ ] Deliverable works in the real running app/export, not only tests
- [ ] fa + en screenshots checked (RTL, no vertical-letter bug) if visual
- [ ] Budgets in docs/10 respected; numbers recorded if perf-relevant
- [ ] Commit pushed, CI green, PROGRESS.md evidence written
