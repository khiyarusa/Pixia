---
name: persian-rtl-ui
description: Persian/English UI, RTL layout, human copy, Vazirmatn. Load for any UI/copy stage.
---

# persian-rtl-ui

- Human Persian, short and warm («بازی‌تو بساز», «اجرا کن»); banned AI-sounding filler. Glossary in docs/14 locked.
- dir=rtl + logical CSS properties; rail mirrors; directional icons mirror, others do not; canvas coords never mirror.
- Vazirmatn bundled (OFL); line-height 1.6 fa body; Persian digits in prose, Latin in numeric fields/code.
- Bidi isolation (<bdi>) for file names/code inside fa text; Jalali dates in fa UI.
- Vertical letter-under-letter text = release-blocking bug; screenshot fa home/editor/inspector/dialog every visual stage.
- Creator corner «ساختهٔ امین» discreet on home + About.

## Checklist before claiming done

- [ ] Deliverable works in the real running app/export, not only tests
- [ ] fa + en screenshots checked (RTL, no vertical-letter bug) if visual
- [ ] Budgets in docs/10 respected; numbers recorded if perf-relevant
- [ ] Commit pushed, CI green, PROGRESS.md evidence written
